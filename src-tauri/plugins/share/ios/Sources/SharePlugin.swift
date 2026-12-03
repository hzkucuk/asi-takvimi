import Foundation
import SwiftRs
import Tauri
import UIKit
import WebKit

struct ShareArgs: Decodable {
  let text: String
}

class SharePlugin: Plugin {
  @objc public func shareText(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ShareArgs.self)
    DispatchQueue.main.async {
      guard let vc = self.manager.viewController else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      let activity = UIActivityViewController(activityItems: [args.text], applicationActivities: nil)
      // iPad'de popover için kaynak gerekir.
      if let pop = activity.popoverPresentationController {
        pop.sourceView = vc.view
        pop.sourceRect = CGRect(x: vc.view.bounds.midX, y: vc.view.bounds.midY, width: 0, height: 0)
        pop.permittedArrowDirections = []
      }
      vc.present(activity, animated: true)
      invoke.resolve()
    }
  }
}

@_cdecl("init_plugin_asi_share")
public func initPlugin() -> Plugin {
  return SharePlugin()
}
