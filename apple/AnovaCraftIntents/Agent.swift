// Swift side of the bridge to AnovaCraft's agent tools: JSON in, JSON out.

import Foundation

/// A tool call that failed; the message is the tool's own explanation.
struct AgentFailure: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

/// The reply of one tool call.
struct AgentReply {
    /// Markdown text for people.
    let text: String
    /// The tool's structured result.
    let data: [String: Any]
}

enum Agent {
    /// The folder actions write in, each in a folder of its own: in the
    /// app's temporary directory, and the only one the tools may use.
    static let workFolder: URL = {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("AnovaCraftIntents", isDirectory: true)
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        if let json = try? JSONSerialization.data(withJSONObject: [url.path]),
           let text = String(data: json, encoding: .utf8) {
            text.withCString { anovacraft_agent_set_folders($0) }
        }
        return url
    }()

    private static func decode(_ pointer: UnsafeMutablePointer<CChar>?) throws -> [String: Any] {
        guard let pointer else { throw AgentFailure(message: "AnovaCraft gave no answer.") }
        defer { anovacraft_agent_free(pointer) }
        let text = String(cString: pointer)
        guard let data = text.data(using: .utf8),
              let object = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw AgentFailure(message: "AnovaCraft's answer could not be read.")
        }
        if object["ok"] as? Bool != true {
            throw AgentFailure(message: object["error"] as? String ?? "The step failed.")
        }
        return object
    }

    /// Run tool `name` with `arguments`.
    @discardableResult
    static func call(_ name: String, _ arguments: [String: Any] = [:]) throws -> AgentReply {
        _ = workFolder
        let json = try JSONSerialization.data(withJSONObject: arguments)
        let args = String(data: json, encoding: .utf8) ?? "{}"
        let object = try name.withCString { tool in
            try args.withCString { try decode(anovacraft_agent_call(tool, $0)) }
        }
        return AgentReply(text: object["text"] as? String ?? "", data: object["data"] as? [String: Any] ?? [:])
    }

    /// Run `body` on the (first) table of a file given to an action, with a
    /// folder of its own for what it writes. The file's tables are closed and
    /// the folder is removed when it ends: the app keeps running between
    /// actions, and shares its open tables with them.
    static func withTable<T>(of data: Data, named name: String, _ body: (_ table: String, _ folder: URL) throws -> T) throws -> T {
        try withFolder { folder in
            // Shortcuts may hand over data without a path; the name says the format.
            let plain = (name as NSString).lastPathComponent
            let file = folder.appendingPathComponent(plain.isEmpty ? "data.csv" : plain)
            try data.write(to: file)
            let object = try file.path.withCString { try decode(anovacraft_agent_open($0)) }
            let tables = object["tables"] as? [String] ?? []
            defer { close(tables) }
            guard let table = tables.first else { throw AgentFailure(message: "The file holds no table.") }
            let out = folder.appendingPathComponent("out", isDirectory: true)
            try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
            return try body(table, out)
        }
    }

    /// Run `body` with a new folder, removed afterwards.
    static func withFolder<T>(_ body: (URL) throws -> T) throws -> T {
        let folder = workFolder.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        return try body(folder)
    }

    /// Close tables an action opened.
    static func close(_ tables: [String]) {
        guard !tables.isEmpty, let json = try? JSONSerialization.data(withJSONObject: ["tables": tables]),
              let args = String(data: json, encoding: .utf8) else { return }
        "close".withCString { c in args.withCString { a in anovacraft_agent_free(anovacraft_phone_call(c, a)) } }
    }

    /// Write `table` (a project with its reports, or data, by `name`'s
    /// extension) into `folder` and return the file's contents.
    static func file(of table: String, named name: String, in folder: URL) throws -> Data {
        let url = folder.appendingPathComponent(name)
        try call("save_table", ["table": table, "path": url.path])
        return try Data(contentsOf: url)
    }
}
