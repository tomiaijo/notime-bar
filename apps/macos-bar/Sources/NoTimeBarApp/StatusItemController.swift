import AppKit
import NoTimeBarCore
import SwiftUI

@MainActor
final class StatusItemController: NSObject, NSPopoverDelegate {
    private let statusItem: NSStatusItem
    private let popover: NSPopover
    private let store: NoTimeStore

    init(store: NoTimeStore) {
        self.store = store
        self.statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        self.popover = NSPopover()
        super.init()
        self.configureStatusItem()
        self.configurePopover()
        self.store.onMenuBarTitleChanged = { [weak self] title in
            self?.statusItem.button?.title = title
        }
    }

    private func configureStatusItem() {
        guard let button = self.statusItem.button else { return }
        button.title = self.store.menuBarTitle
        button.toolTip = "NoTimeBar"
        button.target = self
        button.action = #selector(togglePanel)
    }

    private func configurePopover() {
        self.popover.behavior = .transient
        self.popover.delegate = self
        self.popover.contentSize = NSSize(width: 620, height: 168)
        self.popover.contentViewController = NSHostingController(
            rootView: PanelRootView(store: self.store))
    }

    @objc private func togglePanel() {
        guard let button = self.statusItem.button else { return }
        if self.popover.isShown {
            self.popover.performClose(nil)
        } else {
            self.popover.show(relativeTo: button.bounds, of: button, preferredEdge: .minY)
            NSApp.activate(ignoringOtherApps: true)
        }
    }
}
