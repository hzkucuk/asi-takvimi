import Foundation
import Tauri
import WidgetKit

// Widget verisi: App Group UserDefaults'a yazılır, ardından widget zaman çizelgeleri yenilenir.
extension NativePlugin {
  @objc public func widgetUpdate(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(WidgetArgs.self)
    UserDefaults(suiteName: AsiCache.appGroup)?.set(args.json, forKey: AsiCache.widgetKey)
    WidgetCenter.shared.reloadAllTimelines()
    invoke.resolve()
  }
}
