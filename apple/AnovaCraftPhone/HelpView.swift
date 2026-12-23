// The books the app carries (Help ▸ Quick guide, Reference manual and
// Validation study on the desktop), the open-source licences and About.
// The PDFs are the ones built into the engine library
// (anovacraft_bundled_document), so the phone holds no second copy.

import PDFKit
import SwiftUI

enum BundledDocument: UInt32, CaseIterable, Identifiable {
    case quickGuide = 0, reference = 1, validation = 2, notices = 3
    /// The iPhone app's own books (docs/iphone-guide, docs/iphone-manual).
    case phoneQuickGuide = 4, phoneReference = 5

    var id: UInt32 { rawValue }

    var title: String {
        switch self {
        case .quickGuide, .phoneQuickGuide: "Quick Guide"
        case .reference, .phoneReference: "Reference Manual"
        case .validation: "Validation Study"
        case .notices: "Open-source licences"
        }
    }

    /// The bytes, without copying (they live as long as the app).
    var data: Data? {
        let bytes = anovacraft_bundled_document(rawValue)
        guard let pointer = bytes.data, bytes.len > 0 else { return nil }
        return Data(bytesNoCopy: UnsafeMutableRawPointer(mutating: pointer), count: bytes.len, deallocator: .none)
    }
}

/// The Help section of the Manual tab.
struct HelpBooksSection: View {
    var body: some View {
        Section {
            ForEach([BundledDocument.phoneQuickGuide, .phoneReference, .validation]) { book in
                NavigationLink(book.title) { BookScreen(book: book) }
            }
            NavigationLink("About AnovaCraft") { AboutScreen() }
        }
    }
}

/// A book as a PDF, searchable, with Share.
struct BookScreen: View {
    let book: BundledDocument
    @State private var shared: URL?
    @State private var pdf: PDFDocument?
    @State private var missing = false

    var body: some View {
        Group {
            if let pdf {
                PDFReader(document: pdf)
            } else if !missing {
                Color.clear
            } else {
                Text("This book is not in this build.").foregroundStyle(Color.secondary)
            }
        }
        .onAppear {
            guard pdf == nil else { return }
            pdf = book.data.flatMap(PDFDocument.init(data:))
            missing = pdf == nil
        }
        .navigationTitle(book.title)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { share() } label: { Icon(name: "share", size: 22) }
                    .accessibilityLabel("Share")
            }
        }
        .sheet(item: Binding(get: { shared.map(SharedFile.init) }, set: { if $0 == nil { shared = nil } })) { file in
            ActivityView(items: [file.url])
        }
    }

    private func share() {
        guard let data = book.data else { return }
        let url = temporaryFile("AnovaCraft \(book.title).pdf")
        if (try? data.write(to: url)) != nil { shared = url }
    }
}

struct PDFReader: UIViewRepresentable {
    let document: PDFDocument

    func makeUIView(context: Context) -> PDFView {
        let view = PDFView()
        view.document = document
        view.autoScales = true
        view.displayMode = .singlePageContinuous
        view.usePageViewController(false)
        return view
    }

    func updateUIView(_ view: PDFView, context: Context) {}
}

struct AboutScreen: View {
    private var version: String {
        let info = Bundle.main.infoDictionary
        let short = info?["CFBundleShortVersionString"] as? String ?? ""
        let build = info?["CFBundleVersion"] as? String ?? ""
        return build.isEmpty ? short : "\(short) (\(build))"
    }

    var body: some View {
        List {
            Section {
                LabeledValue(label: "Version", value: version)
            }
            Section {
                NavigationLink(BundledDocument.notices.title) { LicencesScreen() }
            }
        }
        .navigationTitle("About AnovaCraft")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// The licence notices of the fonts, icons, data and libraries in the app.
struct LicencesScreen: View {
    @State private var lines: [String] = []

    var body: some View {
        List(lines.indices, id: \.self) { i in
            Text(lines[i]).font(.system(.caption, design: .monospaced)).listRowSeparator(.hidden)
        }
        .listStyle(.plain)
        .navigationTitle("Open-source licences")
        .navigationBarTitleDisplayMode(.inline)
        .task {
            if lines.isEmpty, let data = BundledDocument.notices.data {
                lines = String(decoding: data, as: UTF8.self).components(separatedBy: "\n")
            }
        }
    }
}
