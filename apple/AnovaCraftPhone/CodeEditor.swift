// A Rhai code editor for the iPhone: highlighting, line numbers with block
// folding, the error
// line marked, the bracket matching the one at the cursor tinted, completion
// of script functions and of column names inside quotes in a bar above the
// keyboard, and find and replace. Used by the script editor, notebook cells
// and the formula editor.

import CoreText
import SwiftUI
import UIKit

/// What the editor's owner can ask of it.
@MainActor
final class CodeEditorControl: ObservableObject {
    fileprivate weak var view: CodeTextView?

    /// The selected text (empty when nothing is selected) and the line it
    /// starts on.
    var selection: (text: String, firstLine: Int) {
        guard let view, let range = Range(view.selectedRange, in: view.text), !range.isEmpty else { return ("", 1) }
        let before = view.text[..<range.lowerBound]
        return (String(view.text[range]), before.filter { $0 == "\n" }.count + 1)
    }

    /// Move the cursor to the start of `line` (from 1) and show it.
    func go(toLine line: Int) {
        guard let view else { return }
        view.unfoldAll()
        let ns = view.text as NSString
        var location = 0
        var current = 1
        while current < line, location < ns.length {
            let r = ns.lineRange(for: NSRange(location: location, length: 0))
            location = NSMaxRange(r)
            current += 1
        }
        view.becomeFirstResponder()
        view.selectedRange = NSRange(location: min(location, ns.length), length: 0)
        view.scrollRangeToVisible(view.selectedRange)
    }

    /// Fold every `{ … }` block that spans lines.
    func foldAll() { view?.foldAll() }

    /// Show every folded block again.
    func unfoldAll() { view?.unfoldAll() }

    /// Insert `text` at the cursor, replacing any selection.
    func insert(_ text: String) {
        guard let view else { return }
        view.insertText(text)
    }

    /// Select the next match of `term` after the cursor (wrapping); false
    /// when there is none.
    @discardableResult
    func find(_ term: String, matchCase: Bool, wholeNames: Bool, backwards: Bool = false) -> Bool {
        guard let view, !term.isEmpty else { return false }
        let ranges = CodeEditorControl.matches(of: term, in: view.text, matchCase: matchCase, wholeNames: wholeNames)
        guard !ranges.isEmpty else { return false }
        let cursor = backwards ? view.selectedRange.location : NSMaxRange(view.selectedRange)
        let next = backwards
            ? (ranges.last { $0.location < cursor } ?? ranges.last!)
            : (ranges.first { $0.location >= cursor } ?? ranges.first!)
        view.selectedRange = next
        view.scrollRangeToVisible(next)
        return true
    }

    /// Replace the selected match of `term`, then find the next.
    func replace(_ term: String, with replacement: String, matchCase: Bool, wholeNames: Bool) {
        guard let view else { return }
        let selected = (view.text as NSString).substring(with: view.selectedRange)
        let same = matchCase ? selected == term : selected.caseInsensitiveCompare(term) == .orderedSame
        if same, let range = view.selectedTextRange { view.replace(range, withText: replacement) }
        find(term, matchCase: matchCase, wholeNames: wholeNames)
    }

    /// Replace every match; returns how many.
    @discardableResult
    func replaceAll(_ term: String, with replacement: String, matchCase: Bool, wholeNames: Bool) -> Int {
        guard let view, !term.isEmpty else { return 0 }
        let ranges = CodeEditorControl.matches(of: term, in: view.text, matchCase: matchCase, wholeNames: wholeNames)
        guard !ranges.isEmpty else { return 0 }
        let ns = NSMutableString(string: view.text)
        for r in ranges.reversed() { ns.replaceCharacters(in: r, with: replacement) }
        view.replaceAllText(ns as String)
        return ranges.count
    }

    static func matches(of term: String, in text: String, matchCase: Bool, wholeNames: Bool) -> [NSRange] {
        let ns = text as NSString
        var out: [NSRange] = []
        var from = 0
        let options: NSString.CompareOptions = matchCase ? [] : [.caseInsensitive]
        while from < ns.length {
            let r = ns.range(of: term, options: options, range: NSRange(location: from, length: ns.length - from))
            if r.location == NSNotFound { break }
            from = NSMaxRange(r)
            if wholeNames {
                let isName: (unichar) -> Bool = { c in
                    guard let s = Unicode.Scalar(c) else { return false }
                    return CharacterSet.alphanumerics.contains(s) || c == 95
                }
                if r.location > 0 && isName(ns.character(at: r.location - 1)) { continue }
                if NSMaxRange(r) < ns.length && isName(ns.character(at: NSMaxRange(r))) { continue }
            }
            out.append(r)
        }
        return out
    }
}

/// The editor itself.
struct CodeEditor: UIViewRepresentable {
    @Binding var text: String
    var control: CodeEditorControl
    /// Line (from 1) to mark as the error's.
    var errorLine: Int? = nil
    /// Words offered for completion outside quotes (script functions).
    var functions: [ApiFunction] = []
    /// Names offered inside quotes (the current table's columns).
    var columns: [String] = []
    var lineNumbers = true
    /// Grow to fit the text instead of scrolling (notebook cells).
    var fitsText = false
    var accessibilityName = "Script"

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> CodeTextView {
        let view = CodeTextView(lineNumbers: lineNumbers)
        view.delegate = context.coordinator
        view.isScrollEnabled = !fitsText
        view.accessibilityLabel = accessibilityName
        view.text = text
        let bar = CompletionBar()
        bar.onPick = { [weak view] word, replace in view?.complete(word, replacing: replace) }
        context.coordinator.bar = bar
        view.inputAccessoryView = bar
        control.view = view
        context.coordinator.restyle(view)
        return view
    }

    func updateUIView(_ view: CodeTextView, context: Context) {
        context.coordinator.parent = self
        control.view = view
        if view.text != text {
            view.text = text
            view.unfoldAll()
        }
        if view.errorLine != errorLine {
            view.errorLine = errorLine
            if errorLine != nil { view.unfoldAll() }
        }
        context.coordinator.restyle(view)
    }

    @available(iOS 16.0, *)
    func sizeThatFits(_ proposal: ProposedViewSize, uiView: CodeTextView, context: Context) -> CGSize? {
        guard fitsText, let width = proposal.width else { return nil }
        let size = uiView.sizeThatFits(CGSize(width: width, height: .greatestFiniteMagnitude))
        return CGSize(width: width, height: max(44, size.height))
    }

    final class Coordinator: NSObject, UITextViewDelegate {
        var parent: CodeEditor
        var bar: CompletionBar?
        private var styledText = ""
        private var styledCursor = -1
        private var styledError: Int?

        init(_ parent: CodeEditor) { self.parent = parent }

        func textViewDidChange(_ view: UITextView) {
            parent.text = view.text
            (view as! CodeTextView).refold()
            restyle(view as! CodeTextView)
            suggest(view as! CodeTextView)
        }

        func textViewDidChangeSelection(_ view: UITextView) {
            (view as! CodeTextView).unfoldAtCursor()
            restyle(view as! CodeTextView)
            suggest(view as! CodeTextView)
        }

        func textView(_ view: UITextView, shouldChangeTextIn range: NSRange, replacementText text: String) -> Bool {
            (view as? CodeTextView)?.shiftFolds(editing: range, by: (text as NSString).length - range.length)
            // Keep the indent of the line on Return.
            guard text == "\n" else { return true }
            let ns = view.text as NSString
            let line = ns.substring(with: ns.lineRange(for: NSRange(location: range.location, length: 0)))
            let indent = String(line.prefix { $0 == " " || $0 == "\t" })
            let opens = line.trimmingCharacters(in: .whitespacesAndNewlines).hasSuffix("{")
            view.insertText("\n" + indent + (opens ? "    " : ""))
            return false
        }

        func restyle(_ view: CodeTextView) {
            let cursor = view.selectedRange.location
            guard view.text != styledText || cursor != styledCursor || view.errorLine != styledError else { return }
            styledText = view.text
            styledCursor = cursor
            styledError = view.errorLine
            RhaiHighlighter.apply(to: view, cursor: cursor)
        }

        /// Offer completions for the word before the cursor.
        func suggest(_ view: CodeTextView) {
            guard let bar else { return }
            let ns = view.text as NSString
            let end = view.selectedRange.location
            guard view.selectedRange.length == 0, end <= ns.length else { bar.show([], prefixLength: 0); return }
            var start = end
            while start > 0 {
                let c = ns.character(at: start - 1)
                guard let s = Unicode.Scalar(c), CharacterSet.alphanumerics.contains(s) || c == 95 || (inQuotes(ns, end) && c == 32) else { break }
                start -= 1
            }
            let prefix = ns.substring(with: NSRange(location: start, length: end - start))
            let quoted = inQuotes(ns, end)
            let candidates: [String]
            if quoted {
                candidates = parent.columns.filter { prefix.isEmpty || $0.lowercased().hasPrefix(prefix.lowercased()) }
            } else if prefix.count >= 2 {
                candidates = parent.functions.map(\.name).filter { $0.hasPrefix(prefix) && $0 != prefix }
            } else {
                candidates = []
            }
            if bar.signatures.count != parent.functions.count {
                bar.signatures = Dictionary(parent.functions.map { ($0.name, $0.signatures.first ?? $0.name) }, uniquingKeysWith: { a, _ in a })
            }
            bar.show(Array(candidates.prefix(30)), prefixLength: end - start)
        }

        private func inQuotes(_ ns: NSString, _ end: Int) -> Bool {
            let line = ns.lineRange(for: NSRange(location: end, length: 0))
            let before = ns.substring(with: NSRange(location: line.location, length: end - line.location))
            return before.filter { $0 == "\"" }.count % 2 == 1
        }
    }
}

/// The text view: a gutter of line numbers that scrolls with the text, with
/// ⊟/⊞ beside each line that opens a `{ … }` block to fold and unfold it (a
/// folded block shows as `{…}`; its lines are hidden, not removed).
final class CodeTextView: UITextView, NSLayoutManagerDelegate {
    var errorLine: Int?
    private let gutter = Gutter()
    private let showsNumbers: Bool
    /// The text or its layout changed since the line numbers were drawn.
    fileprivate var numbersStale = true
    private var numberedWidth: CGFloat = 0
    /// The text and error line last coloured, and the brackets tinted then.
    fileprivate var coloured: (text: String, error: Int?)?
    fileprivate var tinted: [NSRange] = []
    /// Positions of the `{` of each folded block.
    private(set) var folds: Set<Int> = []
    /// What the folds hide: the text between each folded `{` and its `}`.
    private var foldedRanges: [NSRange] = []
    private lazy var foldTap = UITapGestureRecognizer(target: self, action: #selector(tappedGutter(_:)))
    static let gutterWidth: CGFloat = 42

    init(lineNumbers: Bool) {
        showsNumbers = lineNumbers
        let storage = NSTextStorage()
        let layout = NSLayoutManager()
        storage.addLayoutManager(layout)
        let container = NSTextContainer(size: CGSize(width: 0, height: CGFloat.greatestFiniteMagnitude))
        container.widthTracksTextView = true
        layout.addTextContainer(container)
        super.init(frame: .zero, textContainer: container)
        layout.delegate = self
        font = RhaiHighlighter.font
        autocapitalizationType = .none
        autocorrectionType = .no
        smartQuotesType = .no
        smartDashesType = .no
        smartInsertDeleteType = .no
        spellCheckingType = .no
        keyboardType = .asciiCapable
        backgroundColor = .clear
        alwaysBounceVertical = true
        if lineNumbers {
            textContainerInset = UIEdgeInsets(top: 8, left: Self.gutterWidth + 4, bottom: 8, right: 6)
            gutter.textView = self
            addSubview(gutter)
            addGestureRecognizer(foldTap)
        } else {
            textContainerInset = UIEdgeInsets(top: 8, left: 4, bottom: 8, right: 4)
        }
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    override func layoutSubviews() {
        super.layoutSubviews()
        guard showsNumbers else { return }
        // Scrolling lays the view out at every step; the numbers scroll with
        // the text and are drawn again only when it changed.
        let frame = CGRect(x: 0, y: 0, width: Self.gutterWidth, height: max(contentSize.height, bounds.height))
        guard numbersStale || gutter.frame != frame || numberedWidth != bounds.width else { return }
        gutter.frame = frame
        numberedWidth = bounds.width
        numbersStale = false
        gutter.setNeedsDisplay()
    }

    /// Replace the whole text as one step that Undo takes back.
    func replaceAllText(_ new: String) {
        let all = textRange(from: beginningOfDocument, to: endOfDocument)
        if let all { replace(all, withText: new) }
    }

    /// Put `word` in place of the `replacing` characters before the cursor
    /// and the rest of the word after it.
    func complete(_ word: String, replacing: Int) {
        let ns = text as NSString
        var end = selectedRange.location
        while end < ns.length, let u = UnicodeScalar(ns.character(at: end)),
              CharacterSet.alphanumerics.contains(u) || u == "_" {
            end += 1
        }
        guard let start = position(from: beginningOfDocument, offset: selectedRange.location - replacing),
              let stop = position(from: beginningOfDocument, offset: end),
              let range = textRange(from: start, to: stop) else { return }
        replace(range, withText: word)
    }

    // MARK: Folding

    /// The character index where each line starts.
    func lineStarts() -> [Int] {
        let ns = text as NSString
        var starts = [0]
        var i = 0
        while i < ns.length {
            let end = NSMaxRange(ns.lineRange(for: NSRange(location: i, length: 0)))
            if end < ns.length || ns.hasSuffix("\n") { starts.append(end) }
            i = end
        }
        return starts
    }

    /// The `{` on the line starting at `start` whose `}` is on a later line,
    /// with that `}`'s position.
    func block(onLineAt start: Int) -> (open: Int, close: Int)? {
        let ns = text as NSString
        let line = ns.lineRange(for: NSRange(location: start, length: 0))
        var i = line.location
        while i < NSMaxRange(line) {
            if ns.character(at: i) == 123, let pair = RhaiHighlighter.matchingBrackets(ns, cursor: i + 1),
               pair.count == 2, pair[0].location == i, pair[1].location >= NSMaxRange(line) {
                return (i, pair[1].location)
            }
            i += 1
        }
        return nil
    }

    func isHidden(_ index: Int) -> Bool { foldedRanges.contains { NSLocationInRange(index, $0) } }

    func toggleFold(at open: Int) {
        if folds.contains(open) { folds.remove(open) } else { folds.insert(open) }
        refold()
    }

    func foldAll() {
        folds = Set(lineStarts().compactMap { block(onLineAt: $0)?.open })
        refold()
    }

    func unfoldAll() {
        guard !folds.isEmpty else { return }
        folds = []
        refold()
    }

    /// Keep folds in place when text changes in `range` by `delta`
    /// characters; a fold the change touches opens.
    func shiftFolds(editing range: NSRange, by delta: Int) {
        guard !folds.isEmpty else { return }
        let ns = text as NSString
        var kept: Set<Int> = []
        for open in folds {
            let close = (RhaiHighlighter.matchingBrackets(ns, cursor: open + 1)?.last?.location) ?? open
            if NSMaxRange(range) <= open { kept.insert(open + delta) }
            else if range.location > close { kept.insert(open) }
        }
        folds = kept
    }

    /// Work out what the folds hide and lay the text out again.
    func refold() {
        if folds.isEmpty && foldedRanges.isEmpty { return }
        let ns = text as NSString
        foldedRanges = folds.sorted().compactMap { open in
            guard open < ns.length, ns.character(at: open) == 123,
                  let close = RhaiHighlighter.matchingBrackets(ns, cursor: open + 1)?.last?.location, close > open + 1
            else { return nil }
            return NSRange(location: open + 1, length: close - open - 1)
        }
        folds = Set(foldedRanges.map { $0.location - 1 })
        let all = NSRange(location: 0, length: ns.length)
        layoutManager.invalidateGlyphs(forCharacterRange: all, changeInLength: 0, actualCharacterRange: nil)
        layoutManager.invalidateLayout(forCharacterRange: all, actualCharacterRange: nil)
        if let inside = foldedRanges.first(where: { NSLocationInRange(selectedRange.location, $0) }) {
            selectedRange = NSRange(location: NSMaxRange(inside), length: 0)
        }
        setNeedsLayout()
        gutter.setNeedsDisplay()
    }

    /// Open the fold the cursor went into.
    func unfoldAtCursor() {
        let at = selectedRange.location
        let opened = foldedRanges.filter { at > $0.location && at < NSMaxRange($0) }
        guard !opened.isEmpty else { return }
        for r in opened { folds.remove(r.location - 1) }
        refold()
    }

    override func gestureRecognizerShouldBegin(_ recognizer: UIGestureRecognizer) -> Bool {
        if recognizer === foldTap { return recognizer.location(in: self).x < Self.gutterWidth - 12 }
        return super.gestureRecognizerShouldBegin(recognizer)
    }

    @objc private func tappedGutter(_ recognizer: UITapGestureRecognizer) {
        let y = recognizer.location(in: self).y - textContainerInset.top
        for start in lineStarts() where start < (text as NSString).length && !isHidden(start) {
            let frame = layoutManager.lineFragmentRect(forGlyphAt: layoutManager.glyphIndexForCharacter(at: start), effectiveRange: nil)
            if y >= frame.minY && y < frame.maxY {
                if let b = block(onLineAt: start) { toggleFold(at: b.open) }
                return
            }
        }
    }

    // A folded block keeps its `{` and `}` and shows `…` between them: the
    // characters between get no glyphs that draw and no width, and its line
    // breaks break no lines.
    func layoutManager(_ layoutManager: NSLayoutManager, shouldGenerateGlyphs glyphs: UnsafePointer<CGGlyph>,
                       properties props: UnsafePointer<NSLayoutManager.GlyphProperty>,
                       characterIndexes charIndexes: UnsafePointer<Int>, font aFont: UIFont,
                       forGlyphRange glyphRange: NSRange) -> Int {
        guard !foldedRanges.isEmpty else { return 0 }
        let count = glyphRange.length
        var outGlyphs: [CGGlyph] = []
        var outProps: [NSLayoutManager.GlyphProperty] = []
        var outIndexes: [Int] = []
        var changed = false
        var ellipsis: CGGlyph = 0
        var dots: UniChar = 0x2026
        CTFontGetGlyphsForCharacters(aFont as CTFont, &dots, &ellipsis, 1)
        for i in 0..<count {
            let c = charIndexes[i]
            if isHidden(c) {
                changed = true
                outGlyphs.append(glyphs[i])
                outProps.append(.null)
                outIndexes.append(c)
            } else {
                outGlyphs.append(glyphs[i])
                outProps.append(props[i])
                outIndexes.append(c)
                if folds.contains(c) {
                    // The folded block's `{` is followed by a `…` of its own.
                    changed = true
                    outGlyphs.append(ellipsis)
                    outProps.append([])
                    outIndexes.append(c)
                }
            }
        }
        guard changed else { return 0 }
        layoutManager.setGlyphs(outGlyphs, properties: outProps, characterIndexes: outIndexes, font: aFont,
                                forGlyphRange: NSRange(location: glyphRange.location, length: outGlyphs.count))
        return outGlyphs.count
    }

    func layoutManager(_ layoutManager: NSLayoutManager, shouldUse action: NSLayoutManager.ControlCharacterAction,
                       forControlCharacterAt charIndex: Int) -> NSLayoutManager.ControlCharacterAction {
        isHidden(charIndex) ? .zeroAdvancement : action
    }

    /// Line numbers (the error's marked) and fold marks.
    final class Gutter: UIView {
        weak var textView: CodeTextView?

        override init(frame: CGRect) {
            super.init(frame: frame)
            isOpaque = false
            isUserInteractionEnabled = false
            contentMode = .redraw
        }

        required init?(coder: NSCoder) { fatalError("not used") }

        override func draw(_ rect: CGRect) {
            guard let view = textView else { return }
            let layout = view.layoutManager
            layout.ensureLayout(for: view.textContainer)
            let ns = view.text as NSString
            let top = view.textContainerInset.top
            let numberRight = CodeTextView.gutterWidth - 2
            for (k, start) in view.lineStarts().enumerated() {
                if start < ns.length && view.isHidden(start) { continue }
                let frame: CGRect
                if start < ns.length {
                    frame = layout.lineFragmentRect(forGlyphAt: layout.glyphIndexForCharacter(at: start), effectiveRange: nil)
                } else if !layout.extraLineFragmentRect.isEmpty {
                    frame = layout.extraLineFragmentRect
                } else {
                    frame = CGRect(x: 0, y: 0, width: 0, height: view.font?.lineHeight ?? 17)
                }
                let y = frame.minY + top
                if y > rect.maxY { break }
                if y + frame.height < rect.minY { continue }
                let line = k + 1
                let isError = line == view.errorLine
                let attributes: [NSAttributedString.Key: Any] = [
                    .font: UIFont.monospacedDigitSystemFont(ofSize: 11, weight: isError ? .bold : .regular),
                    .foregroundColor: isError ? UIColor.systemRed : UIColor.tertiaryLabel,
                ]
                let label = ((isError ? "▸" : "") + "\(line)") as NSString
                let size = label.size(withAttributes: attributes)
                label.draw(at: CGPoint(x: numberRight - size.width, y: y + (frame.height - size.height) / 2), withAttributes: attributes)
                if start < ns.length, let block = view.block(onLineAt: start) {
                    let mark = (view.folds.contains(block.open) ? "⊞" : "⊟") as NSString
                    let markAttributes: [NSAttributedString.Key: Any] = [
                        .font: UIFont.systemFont(ofSize: 12), .foregroundColor: UIColor.secondaryLabel,
                    ]
                    let markSize = mark.size(withAttributes: markAttributes)
                    mark.draw(at: CGPoint(x: 2, y: y + (frame.height - markSize.height) / 2), withAttributes: markAttributes)
                }
            }
        }
    }
}

/// Rhai highlighting by a small scanner: comments, strings, numbers,
/// keywords and function calls; the error line tinted; the bracket
/// matching the one at the cursor tinted.
enum RhaiHighlighter {
    static let font = UIFont.monospacedSystemFont(ofSize: 14, weight: .regular)
    static let keywords: Set<String> = [
        "let", "const", "if", "else", "switch", "while", "loop", "for", "in", "do", "until", "break", "continue",
        "return", "throw", "try", "catch", "fn", "private", "true", "false", "this", "global",
    ]

    static func apply(to view: CodeTextView, cursor: Int) {
        let text = view.text ?? ""
        let ns = text as NSString
        let storage = view.textStorage
        let selected = view.selectedRange
        if let done = view.coloured, done.error == nil, view.errorLine == nil, done.text == text {
            // Only the cursor moved: tint its brackets.
            storage.beginEditing()
            for r in view.tinted { storage.removeAttribute(.backgroundColor, range: r) }
            view.tinted = matchingBrackets(ns, cursor: cursor) ?? []
            for r in view.tinted { storage.addAttribute(.backgroundColor, value: Palette.bracket, range: r) }
            storage.endEditing()
            view.typingAttributes = [.font: font, .foregroundColor: UIColor.label]
            view.selectedRange = selected
            return
        }
        view.coloured = (text, view.errorLine)
        view.numbersStale = true
        storage.beginEditing()
        let all = NSRange(location: 0, length: ns.length)
        storage.setAttributes([.font: font, .foregroundColor: UIColor.label], range: all)
        var i = 0
        let n = ns.length
        func color(_ r: NSRange, _ c: UIColor) { storage.addAttribute(.foregroundColor, value: c, range: r) }
        while i < n {
            let c = ns.character(at: i)
            if c == 47, i + 1 < n, ns.character(at: i + 1) == 47 { // //
                let end = NSMaxRange(ns.lineRange(for: NSRange(location: i, length: 0)))
                color(NSRange(location: i, length: end - i), .secondaryLabel)
                i = end
            } else if c == 47, i + 1 < n, ns.character(at: i + 1) == 42 { // /*
                let close = ns.range(of: "*/", range: NSRange(location: i + 2, length: n - i - 2))
                let end = close.location == NSNotFound ? n : NSMaxRange(close)
                color(NSRange(location: i, length: end - i), .secondaryLabel)
                i = end
            } else if c == 34 || c == 96 { // " or `
                var j = i + 1
                while j < n, ns.character(at: j) != c {
                    if ns.character(at: j) == 92 { j += 1 }
                    j += 1
                }
                let end = min(j + 1, n)
                color(NSRange(location: i, length: end - i), Palette.string)
                i = end
            } else if let s = Unicode.Scalar(c), CharacterSet.decimalDigits.contains(s) {
                var j = i
                while j < n, let t = Unicode.Scalar(ns.character(at: j)), CharacterSet.alphanumerics.contains(t) || t == "." || t == "_" { j += 1 }
                color(NSRange(location: i, length: j - i), Palette.number)
                i = j
            } else if let s = Unicode.Scalar(c), CharacterSet.letters.contains(s) || c == 95 {
                var j = i
                while j < n, let t = Unicode.Scalar(ns.character(at: j)), CharacterSet.alphanumerics.contains(t) || t == "_" { j += 1 }
                let word = ns.substring(with: NSRange(location: i, length: j - i))
                if keywords.contains(word) {
                    storage.addAttributes([.foregroundColor: Palette.keyword, .font: UIFont.monospacedSystemFont(ofSize: 14, weight: .semibold)],
                                          range: NSRange(location: i, length: j - i))
                } else if j < n, ns.character(at: j) == 40 {
                    color(NSRange(location: i, length: j - i), Palette.call)
                }
                i = j
            } else {
                i += 1
            }
        }
        if let line = view.errorLine {
            var location = 0
            var current = 1
            while current < line, location < n {
                location = NSMaxRange(ns.lineRange(for: NSRange(location: location, length: 0)))
                current += 1
            }
            if location <= n {
                let r = ns.lineRange(for: NSRange(location: min(location, n), length: 0))
                storage.addAttribute(.backgroundColor, value: UIColor.systemRed.withAlphaComponent(0.14), range: r)
            }
        }
        view.tinted = matchingBrackets(ns, cursor: cursor) ?? []
        for r in view.tinted { storage.addAttribute(.backgroundColor, value: Palette.bracket, range: r) }
        storage.endEditing()
        view.typingAttributes = [.font: font, .foregroundColor: UIColor.label]
        view.selectedRange = selected
        view.setNeedsLayout()
    }

    /// The bracket at (or just before) the cursor and its partner.
    static func matchingBrackets(_ ns: NSString, cursor: Int) -> [NSRange]? {
        let opens: [unichar: unichar] = [40: 41, 91: 93, 123: 125]
        let closes: [unichar: unichar] = [41: 40, 93: 91, 125: 123]
        for at in [cursor - 1, cursor] where at >= 0 && at < ns.length {
            let c = ns.character(at: at)
            if let close = opens[c] {
                var depth = 0
                var j = at
                while j < ns.length {
                    let d = ns.character(at: j)
                    if d == c { depth += 1 } else if d == close { depth -= 1; if depth == 0 { return [NSRange(location: at, length: 1), NSRange(location: j, length: 1)] } }
                    j += 1
                }
            } else if let open = closes[c] {
                var depth = 0
                var j = at
                while j >= 0 {
                    let d = ns.character(at: j)
                    if d == c { depth += 1 } else if d == open { depth -= 1; if depth == 0 { return [NSRange(location: j, length: 1), NSRange(location: at, length: 1)] } }
                    j -= 1
                }
            }
        }
        return nil
    }

    enum Palette {
        static let keyword = UIColor { $0.userInterfaceStyle == .dark ? UIColor(red: 0.78, green: 0.60, blue: 0.95, alpha: 1) : UIColor(red: 0.50, green: 0.20, blue: 0.70, alpha: 1) }
        static let string = UIColor { $0.userInterfaceStyle == .dark ? UIColor(red: 0.60, green: 0.85, blue: 0.55, alpha: 1) : UIColor(red: 0.16, green: 0.50, blue: 0.14, alpha: 1) }
        static let number = UIColor { $0.userInterfaceStyle == .dark ? UIColor(red: 0.95, green: 0.72, blue: 0.45, alpha: 1) : UIColor(red: 0.70, green: 0.36, blue: 0.02, alpha: 1) }
        static let call = UIColor { $0.userInterfaceStyle == .dark ? UIColor(red: 0.45, green: 0.78, blue: 0.95, alpha: 1) : UIColor(red: 0.04, green: 0.40, blue: 0.62, alpha: 1) }
        static let bracket = UIColor { $0.userInterfaceStyle == .dark ? UIColor.white.withAlphaComponent(0.18) : UIColor.black.withAlphaComponent(0.12) }
    }
}

/// Completions in a bar above the keyboard: tap one to put it in place of
/// the word being typed. A function shows its shortest signature.
final class CompletionBar: UIInputView {
    var onPick: ((String, Int) -> Void)?
    var signatures: [String: String] = [:]
    private let scroll = UIScrollView()
    private let stack = UIStackView()
    private var prefixLength = 0

    init() {
        super.init(frame: CGRect(x: 0, y: 0, width: 320, height: 44), inputViewStyle: .keyboard)
        allowsSelfSizing = false
        scroll.showsHorizontalScrollIndicator = false
        stack.axis = .horizontal
        stack.spacing = 8
        scroll.addSubview(stack)
        addSubview(scroll)
        scroll.translatesAutoresizingMaskIntoConstraints = false
        stack.translatesAutoresizingMaskIntoConstraints = false
        NSLayoutConstraint.activate([
            scroll.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 8),
            scroll.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -8),
            scroll.topAnchor.constraint(equalTo: topAnchor),
            scroll.bottomAnchor.constraint(equalTo: bottomAnchor),
            stack.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor),
            stack.centerYAnchor.constraint(equalTo: scroll.centerYAnchor),
            stack.heightAnchor.constraint(equalToConstant: 34),
        ])
        show([], prefixLength: 0)
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    func show(_ words: [String], prefixLength: Int) {
        self.prefixLength = prefixLength
        stack.arrangedSubviews.forEach { $0.removeFromSuperview() }
        let shown = words.isEmpty ? ["(", ")", "{", "}", "[", "]", "\"", ";", "#{", "=>"] : words
        for word in shown {
            var config = UIButton.Configuration.gray()
            config.cornerStyle = .capsule
            config.title = word
            if !words.isEmpty, let signature = signatures[word] { config.subtitle = signature }
            config.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { a in
                var a = a
                a.font = UIFont.monospacedSystemFont(ofSize: 14, weight: .medium)
                return a
            }
            config.subtitleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { a in
                var a = a
                a.font = UIFont.monospacedSystemFont(ofSize: 10, weight: .regular)
                return a
            }
            let symbols = words.isEmpty
            let button = UIButton(configuration: config, primaryAction: UIAction { [weak self] _ in
                guard let self else { return }
                self.onPick?(word, symbols ? 0 : self.prefixLength)
            })
            button.accessibilityLabel = symbols ? "Type \(word)" : "Complete \(word)"
            stack.addArrangedSubview(button)
        }
    }
}

/// Find and replace above an editor.
struct FindBar: View {
    var control: CodeEditorControl
    @Binding var shown: Bool
    @State private var term = ""
    @State private var replacement = ""
    @State private var matchCase = false
    @State private var wholeNames = false
    @State private var missing = false
    @State private var replacing = false

    var body: some View {
        VStack(spacing: 6) {
            HStack(spacing: 8) {
                TextField("Find", text: $term)
                    .textFieldStyle(.roundedBorder)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .onSubmit { missing = !control.find(term, matchCase: matchCase, wholeNames: wholeNames) }
                Button { missing = !control.find(term, matchCase: matchCase, wholeNames: wholeNames, backwards: true) } label: {
                    Icon(name: "chevron-up", size: 18)
                }
                .accessibilityLabel("Previous match")
                Button { missing = !control.find(term, matchCase: matchCase, wholeNames: wholeNames) } label: {
                    Icon(name: "chevron-down", size: 18)
                }
                .accessibilityLabel("Next match")
                Button("Done") { shown = false }
            }
            if replacing {
                HStack(spacing: 8) {
                    TextField("Replace with", text: $replacement)
                        .textFieldStyle(.roundedBorder)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    Button("Replace") { control.replace(term, with: replacement, matchCase: matchCase, wholeNames: wholeNames) }
                    Button("All") { control.replaceAll(term, with: replacement, matchCase: matchCase, wholeNames: wholeNames) }
                }
            }
            HStack(spacing: 14) {
                Toggle("Match case", isOn: $matchCase).toggleStyle(.button).controlSize(.small)
                Toggle("Whole names", isOn: $wholeNames).toggleStyle(.button).controlSize(.small)
                Toggle("Replace", isOn: $replacing).toggleStyle(.button).controlSize(.small)
                Spacer()
                if missing { Text("No match").font(.footnote).foregroundStyle(Color.secondary) }
            }
        }
        .padding(8)
        .background(.bar)
    }
}
