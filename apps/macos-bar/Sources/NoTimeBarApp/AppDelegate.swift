import AppKit
import NoTimeBarCore

@MainActor
private var retainedAppDelegate: AppDelegate?

@MainActor
public func runNoTimeBarApp() {
    let app = NSApplication.shared
    let delegate = AppDelegate()
    retainedAppDelegate = delegate
    app.delegate = delegate
    app.setActivationPolicy(.accessory)
    app.run()
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusController: StatusItemController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        _ = notification
        let tokenStore = KeychainTokenStore(service: "fi.notime.notimebar", account: "jwt")
        let store = NoTimeStore(tokenStore: tokenStore, service: PreviewNoTimeCoreService())
        self.statusController = StatusItemController(store: store)
        Task {
            await store.bootstrap()
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        _ = notification
        self.statusController = nil
    }
}
