// The app's entry point. On iPhone it starts the SwiftUI companion app
// (apple/AnovaCraftPhone); everywhere else the whole application is Rust
// (crates/app-gui, linked as libapp_intents.a). The Swift code in this
// executable is also the Shortcuts actions (Intents.swift), which App Intents
// finds by itself.

import Foundation
#if os(iOS)
import UIKit

if UIDevice.current.userInterfaceIdiom == .phone {
    PhoneApp.main()
} else {
    exit(anovacraft_main())
}
#else
exit(anovacraft_main())
#endif
