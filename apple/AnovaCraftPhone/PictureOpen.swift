// Opening a picture (PNG, JPEG, TIFF, BMP) as a table of pixels, with the
// desktop's choices: grey or colour columns, the length of a pixel, and for
// a picture larger than 1024 pixels on a side whether to shrink it, cut out
// a part at full resolution (placed on the picture by dragging), or keep
// every pixel. The engine (crates/app-agent/src/phone/extras/image_open.rs)
// reads the file.

import SwiftUI
import UniformTypeIdentifiers

struct PicturePreview: Decodable {
    let width: Int
    let height: Int
    let colour: Bool
    let pixels: String
    let large: Bool
    let full_allowed: Bool
    let reduced: [Int]
    let crop: [Int]
    let max_side: Int
    let thumbnail: String
    let thumbnail_size: [Int]
}

/// A picture waiting for its choices; `into` is the project it joins (nil:
/// a new document).
struct PictureRequest: Identifiable {
    let id = UUID()
    let url: URL
    let scoped: Bool
    let into: OpenDocument?

    static let extensions: Set<String> = ["png", "jpg", "jpeg", "tif", "tiff", "bmp", "dib"]

    static func isPicture(_ url: URL) -> Bool { extensions.contains(url.pathExtension.lowercased()) }
}

extension UTType {
    /// Pictures, statistics files and workbooks besides the ones Open always offered.
    static var moreOpenable: [UTType] {
        var types: [UTType] = [.png, .jpeg, .tiff, .bmp]
        for ext in ["xlsm", "xlsb", "parquet", "dta", "xpt"] {
            if let t = UTType(filenameExtension: ext) { types.append(t) }
        }
        return types
    }
}

struct PictureOpenSheet: View {
    @EnvironmentObject private var library: Library
    @Environment(\.dismiss) private var dismiss
    let request: PictureRequest
    @State private var thumbnail: UIImage?
    @State private var preview: PicturePreview?
    @State private var failure: String?
    @State private var colour = false
    @State private var size = "reduce"
    @State private var pixelSize = "1"
    /// Cut-out in picture pixels: left, top, width, height.
    @State private var crop: [Int] = [0, 0, 0, 0]
    @State private var opening = false
    @State private var dragStart: [Int]?

    var body: some View {
        NavigationStack {
            Form {
                if let p = preview {
                    Section {
                        picture(p)
                            .listRowInsets(EdgeInsets(top: 8, leading: 8, bottom: 8, trailing: 8))
                        LabeledContent("Size", value: "\(p.width) × \(p.height) pixels")
                        LabeledContent("Pixels", value: p.pixels)
                    }
                    if p.colour {
                        Section {
                            Picker("Columns", selection: $colour) {
                                Text("Grey (one intensity column)").tag(false)
                                Text("Red, green, blue and luminance").tag(true)
                            }
                        }
                    }
                    if p.large {
                        Section {
                            Picker("Larger than \(p.max_side) pixels", selection: $size) {
                                Text("Shrink to \(p.reduced[0]) × \(p.reduced[1])").tag("reduce")
                                Text("Cut out a part").tag("crop")
                                if p.full_allowed { Text("Keep every pixel").tag("full") }
                            }
                            .pickerStyle(.inline)
                            .labelsHidden()
                        } header: {
                            Text("Larger than \(p.max_side) pixels")
                        }
                        if size == "crop" {
                            Section("Cut-out") {
                                Stepper("Left \(crop[0])", value: $crop[0], in: 0...max(0, p.width - crop[2]), step: 16)
                                Stepper("Top \(crop[1])", value: $crop[1], in: 0...max(0, p.height - crop[3]), step: 16)
                                Stepper("Width \(crop[2])", value: $crop[2], in: 1...min(p.max_side, p.width - crop[0]), step: 16)
                                Stepper("Height \(crop[3])", value: $crop[3], in: 1...min(p.max_side, p.height - crop[1]), step: 16)
                            }
                        }
                    }
                    Section {
                        TextField("Pixel size", text: $pixelSize).keyboardType(.decimalPad)
                    } header: {
                        Text("Length of one pixel in x and y units")
                    }
                } else if let failure {
                    Text(failure).foregroundStyle(Color.secondary)
                } else {
                    ProgressView().frame(maxWidth: .infinity)
                }
            }
            .navigationTitle(request.url.lastPathComponent)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Open") { Task { await open() } }
                        .disabled(preview == nil || opening || (TypedNumber.parse(pixelSize) ?? 0) <= 0)
                }
            }
            .task { await load() }
        }
        .onDisappear { if request.scoped { request.url.stopAccessingSecurityScopedResource() } }
    }

    /// The picture, with the cut-out drawn on it and moved by dragging.
    private func picture(_ p: PicturePreview) -> some View {
        GeometryReader { geo in
            let scale = geo.size.width / CGFloat(max(1, p.width))
            ZStack(alignment: .topLeading) {
                if let thumbnail {
                    Image(uiImage: thumbnail).resizable().scaledToFit().frame(width: geo.size.width)
                        .accessibilityLabel("Picture")
                }
                if p.large && size == "crop" {
                    Rectangle()
                        .strokeBorder(Palette.accent, lineWidth: 2)
                        .frame(width: CGFloat(crop[2]) * scale, height: CGFloat(crop[3]) * scale)
                        .offset(x: CGFloat(crop[0]) * scale, y: CGFloat(crop[1]) * scale)
                        .gesture(DragGesture().onChanged { g in
                            let start = dragStart ?? crop
                            dragStart = start
                            let dx = Int(g.translation.width / scale), dy = Int(g.translation.height / scale)
                            crop[0] = min(max(0, start[0] + dx), p.width - crop[2])
                            crop[1] = min(max(0, start[1] + dy), p.height - crop[3])
                        }.onEnded { _ in dragStart = nil })
                        .accessibilityLabel("Cut-out")
                }
            }
        }
        .aspectRatio(CGFloat(max(1, p.width)) / CGFloat(max(1, p.height)), contentMode: .fit)
    }

    private func load() async {
        do {
            let p: PicturePreview = try await Engine.call("image_preview", ["path": request.url.path])
            crop = p.crop
            thumbnail = Data(base64Encoded: p.thumbnail).flatMap(UIImage.init(data:))
            preview = p
        } catch {
            failure = error.localizedDescription
        }
    }

    private func open() async {
        opening = true
        defer { opening = false }
        var args: [String: Any] = [
            "path": request.url.path, "channels": colour ? "rgb" : "grey", "size": size,
            "pixel_size": TypedNumber.parse(pixelSize) ?? 1,
        ]
        if size == "crop" { args["crop"] = crop }
        do {
            let opened: OpenedTables = try await Engine.call("open_image", args)
            // Remembered while the file may still be read.
            if request.into == nil { library.remember(request.url) }
            dismiss()
            await library.present(opened, name: request.url.lastPathComponent, into: request.into)
        } catch {
            library.failure = error.localizedDescription
        }
    }
}
