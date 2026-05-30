import AppKit
import NoTimeBarCore
import SwiftUI

@MainActor
final class StatusItemController: NSObject, NSMenuDelegate {
    private let statusItem: NSStatusItem
    private let menu: NSMenu
    private let contentItem: NSMenuItem
    private let store: NoTimeStore
    private var contentHost: NSHostingView<PanelRootView>?
    private var refreshItem: NSMenuItem?
    private var logoutItem: NSMenuItem?

    init(store: NoTimeStore) {
        self.store = store
        self.statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        self.menu = NSMenu()
        self.contentItem = NSMenuItem()
        super.init()
        self.configureStatusItem()
        self.configureMenu()
        self.store.onMenuBarTitleChanged = { [weak self] title in
            self?.statusItem.button?.title = title
        }
    }

    private func configureStatusItem() {
        guard let button = self.statusItem.button else { return }
        button.title = self.store.menuBarTitle
        button.toolTip = "NoTimeBar"
        self.statusItem.menu = self.menu
    }

    private func configureMenu() {
        self.menu.autoenablesItems = false
        self.menu.delegate = self
        self.menu.addItem(self.contentItem)
        self.menu.addItem(.separator())

        let refreshItem = NSMenuItem(
            title: "Refresh",
            action: #selector(refresh),
            keyEquivalent: "r")
        refreshItem.keyEquivalentModifierMask = [.command]
        refreshItem.target = self
        self.refreshItem = refreshItem
        self.menu.addItem(refreshItem)

        let settingsItem = NSMenuItem(
            title: "Settings...",
            action: #selector(openSettings),
            keyEquivalent: ",")
        settingsItem.keyEquivalentModifierMask = [.command]
        settingsItem.target = self
        self.menu.addItem(settingsItem)

        self.menu.addItem(.separator())

        let logoutItem = NSMenuItem(
            title: "Log Out",
            action: #selector(logout),
            keyEquivalent: "")
        logoutItem.target = self
        self.logoutItem = logoutItem
        self.menu.addItem(logoutItem)

        let quitItem = NSMenuItem(
            title: "Quit NoTimeBar",
            action: #selector(quit),
            keyEquivalent: "q")
        quitItem.keyEquivalentModifierMask = [.command]
        quitItem.target = self
        self.menu.addItem(quitItem)

        self.refreshContentItemView()
        self.updateMenuItemState()
    }

    func menuWillOpen(_ menu: NSMenu) {
        _ = menu
        self.refreshContentItemView()
        self.updateMenuItemState()
    }

    private func refreshContentItemView() {
        let host = NSHostingView(rootView: PanelRootView(store: self.store))
        let width = CGFloat(NoTimeMenuLayout.contentWidth)
        host.frame = NSRect(x: 0, y: 0, width: width, height: 1)
        let fittingSize = host.fittingSize
        host.frame.size = NSSize(width: width, height: max(fittingSize.height, 120))
        self.contentHost = host
        self.contentItem.view = host
    }

    private func updateMenuItemState() {
        self.refreshItem?.isEnabled = self.store.isAuthenticated
        self.logoutItem?.isEnabled = self.store.isAuthenticated
    }

    @objc private func refresh() {
        Task { await self.store.refresh() }
    }

    @objc private func openSettings() {
        NSApp.sendAction(Selector(("showSettingsWindow:")), to: nil, from: nil)
    }

    @objc private func logout() {
        self.store.logout()
        self.updateMenuItemState()
    }

    @objc private func quit() {
        NSApp.terminate(nil)
    }
}
