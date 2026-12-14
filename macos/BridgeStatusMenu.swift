import AppKit

@MainActor
func bridgeStatusMenu(controller: BridgeController?, state: BridgeState, target: AppDelegate) -> NSMenu {
    let menu = NSMenu()
    menu.delegate = target
    menu.autoenablesItems = false
    func add(_ title: String, _ selector: Selector?, enabled: Bool = true, id: String? = nil) {
        let item = NSMenuItem(title: title, action: selector, keyEquivalent: "")
        item.target = target
        item.isEnabled = enabled
        if let id { item.identifier = NSUserInterfaceItemIdentifier(id) }
        menu.addItem(item)
    }
    let status = state == .failed ? controller?.bridgeFailureTitle : nil
    add(status ?? "Bridge: \(state.rawValue)", nil, enabled: false)
    if let controller {
        if state == .failed && controller.controllerMissing {
            add("Connect USB and the S4 power adapter, then choose Start bridge.", nil, enabled: false)
        }
        if controller.sessionHadFailure { add(controller.restartCountLabel, nil, enabled: false) }
        add(controller.run.mode == .ni ? "Screens: NI service" : controller.screens.state.rawValue, nil, enabled: false)
    }
    menu.addItem(.separator())
    add("Start bridge", #selector(AppDelegate.start),
        enabled: controller?.isBusy == false && controller?.requiresReset == false)
    add("Stop bridge", #selector(AppDelegate.stop), enabled: controller?.canStop == true)
    menu.addItem(.separator())
    if controller?.run.mode != .ni {
    add("Enable S4 screens", #selector(AppDelegate.toggleScreens),
        enabled: controller?.screens.busy == false && state != .stopping && state != .recovering, id: "screens.enabled")
    menu.items.last?.state = controller?.screens.preferences.enabled == true ? .on : .off
    if controller?.screens.needsAttention == true {
        add("Enable screens - stop NI driver", #selector(AppDelegate.enableScreens),
            enabled: state == .running && controller?.screens.busy == false, id: "screens.retry")
    }
    }
    if controller?.run.mode != .ni || controller?.isBusy == false {
        add("Restart Native Instruments screen driver", #selector(AppDelegate.restoreDriver),
            enabled: controller?.screens.busy == false && state != .stopping && state != .recovering
                && (controller?.run.mode == .ni || controller?.screens.preferences.enabled == false
                    || controller?.screens.driverRunning != true),
            id: "screens.restore")
    }
    menu.addItem(.separator())
    add("Settings…", #selector(AppDelegate.showSettings))
    if controller?.savedFailureDirectory != nil {
        add("Show last failed run in Finder", #selector(AppDelegate.showFailedRunLog), id: "logs.failure")
    }
    if let controller {
        add("Show bridge logs in Finder", #selector(AppDelegate.showBridgeLogs),
            enabled: FileManager.default.fileExists(atPath: controller.bridgeLogsURL.path), id: "logs.all")
    }
    add("Install Djay mapping…", #selector(AppDelegate.installMapping))
    add("Check controller", #selector(AppDelegate.checkController), enabled: controller?.isBusy == false)
    menu.addItem(.separator())
    add("Quit S4 MK3 Bridge", #selector(AppDelegate.quit))
    return menu
}
