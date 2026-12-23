// The Manual tab: ask a question and read the matching passages of the
// iPhone app's Quick Guide and Reference Manual (the same offline search as
// Help ▸ Ask the manual on the desktop, over the iPhone books).

import SwiftUI

struct ManualHit: Identifiable, Hashable {
    let id = UUID()
    let book: String
    let page: String
    let heading: String
    let text: String
}

struct ManualTab: View {
    @State private var query = ""
    @State private var hits: [ManualHit] = []
    @State private var searched = ""

    var body: some View {
        NavigationStack {
            List {
                if hits.isEmpty && searched.isEmpty {
                    HelpBooksSection()
                    HelpExtrasSection()
                }
                if hits.isEmpty && !searched.isEmpty {
                    Text("No matches for “\(searched)”").foregroundStyle(Color.secondary)
                }
                ForEach(hits) { hit in
                    NavigationLink {
                        ManualPassage(hit: hit)
                    } label: {
                        VStack(alignment: .leading, spacing: 3) {
                            Text(hit.heading).font(.body.weight(.semibold))
                            Text("\(hit.page) · \(hit.book)").font(.subheadline).foregroundStyle(Color.secondary)
                        }
                    }
                }
            }
            .navigationTitle("Manual")
            .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: "Ask the manual")
            .onChange(of: query) { q in
                // An emptied search shows the guides again.
                if q.isEmpty { hits = []; searched = "" }
            }
            .onSubmit(of: .search) { Task { await search() } }
        }
    }

    private func search() async {
        let q = query.trimmingCharacters(in: .whitespaces)
        guard !q.isEmpty else { return }
        let found: [ManualHit] = await Task.detached {
            guard let reply = try? Agent.call("search_manual", ["query": q, "limit": 8, "books": "iphone"]),
                  let list = reply.data["hits"] as? [[String: Any]] else { return [] }
            return list.map {
                ManualHit(book: $0["book"] as? String ?? "", page: $0["page"] as? String ?? "",
                          heading: $0["heading"] as? String ?? "", text: $0["text"] as? String ?? "")
            }
        }.value
        guard !query.isEmpty else { return }
        hits = found
        searched = q
    }
}

struct ManualPassage: View {
    let hit: ManualHit

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                Text(hit.heading).font(.title2.weight(.bold))
                Text("\(hit.page) · \(hit.book)").font(.subheadline).foregroundStyle(Color.secondary)
                ForEach(Array(paragraphs.enumerated()), id: \.offset) { _, p in
                    Text(p)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(20)
        }
        .navigationBarTitleDisplayMode(.inline)
    }

    /// The passage's Markdown, a paragraph at a time, with inline styling.
    private var paragraphs: [AttributedString] {
        hit.text.components(separatedBy: "\n\n").compactMap { block in
            let trimmed = block.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !trimmed.isEmpty else { return nil }
            let plain = trimmed.hasPrefix("#") ? trimmed.trimmingCharacters(in: CharacterSet(charactersIn: "# ")) : trimmed
            let options = AttributedString.MarkdownParsingOptions(interpretedSyntax: .inlineOnlyPreservingWhitespace)
            return (try? AttributedString(markdown: plain, options: options)) ?? AttributedString(plain)
        }
    }
}
