// Project notes (the desktop's Notes pane): free text saved in the project
// file with its tables.

import SwiftUI

struct NotesScreen: View {
    @ObservedObject var doc: OpenDocument
    @State private var text = ""
    @State private var loaded = false

    var body: some View {
        TextEditor(text: $text)
            .padding(.horizontal, 12)
            .navigationTitle("Notes")
            .navigationBarTitleDisplayMode(.inline)
            .task {
                await doc.attach()
                text = doc.project?.notes ?? ""
                loaded = true
            }
            // Saved into the project a moment after typing stops.
            .task(id: text) {
                guard loaded, text != (doc.project?.notes ?? "") else { return }
                try? await Task.sleep(nanoseconds: 600_000_000)
                if !Task.isCancelled { await doc.setNotes(text) }
            }
            .onDisappear {
                if loaded, text != (doc.project?.notes ?? "") { Task { await doc.setNotes(text) } }
            }
    }
}
