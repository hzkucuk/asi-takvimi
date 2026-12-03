import AlarmKit
import AppIntents
import EventKit
import EventKitUI
import Foundation
import SwiftRs
import SwiftUI
import Tauri
import UIKit
import WebKit

// MARK: - Bağımsız veri tipleri

struct StatusResponse: Encodable {
  let status: String
}

struct AlarmArg: Decodable {
  /// Deterministik UUID (Rust üretir).
  let id: String
  /// Unix saniye (yerel saatte aşı günü, `reminder_hour`).
  let at: Double
  let title: String
  let body: String?
}

struct SyncAlarmsArgs: Decodable {
  let alarms: [AlarmArg]
}

struct CalendarArgs: Decodable {
  /// "YYYY-MM-DD" (yerel gün).
  let date: String
  let title: String
  let description: String
  /// Etkinlik alarmı: Unix saniye.
  let alarmAt: Double?
}

// MARK: - AlarmKit (iOS 26+)

/// AlarmKit meta verisi. Widget uzantısı olmadığından ekranda görünmez; alt metin ileride kullanılabilir.
@available(iOS 26.0, *)
struct AsiAlarmMetadata: AlarmMetadata {
  var body: String?
}

@available(iOS 26.0, *)
enum AlarmBridge {
  static func statusString(_ s: AlarmManager.AuthorizationState) -> String {
    switch s {
    case .notDetermined: return "not_determined"
    case .authorized: return "authorized"
    case .denied: return "denied"
    @unknown default: return "denied"
    }
  }

  /// Uygulama hedefindeki `AsiAlarmIntentProvider` (ObjC adıyla) "Aç" düğmesinin niyetini üretir.
  /// App Intents üst verisi yalnızca uygulama hedefinde çıkarıldığı için niyet tipi orada tanımlıdır;
  /// bulunamazsa ikincil düğme eklenmez (yalnızca "Durdur").
  static func openIntent() -> (any LiveActivityIntent)? {
    let sel = NSSelectorFromString("makeOpenIntent")
    guard let cls = NSClassFromString("AsiAlarmIntentProvider") as? NSObject.Type, cls.responds(to: sel) else {
      return nil
    }
    return cls.perform(sel)?.takeUnretainedValue() as? (any LiveActivityIntent)
  }

  static func presentation(title: String, withOpen: Bool) -> AlarmPresentation {
    let resource = LocalizedStringResource(String.LocalizationValue(title))
    let open: AlarmButton? = withOpen
      ? AlarmButton(text: LocalizedStringResource("Aç"), textColor: .white, systemImageName: "arrow.up.forward.app")
      : nil
    let behavior: AlarmPresentation.Alert.SecondaryButtonBehavior? = withOpen ? .custom : nil
    if #available(iOS 26.1, *) {
      return AlarmPresentation(alert: .init(title: resource, secondaryButton: open, secondaryButtonBehavior: behavior))
    } else {
      // 26.0: durdurma düğmesinin metni uygulama tarafından verilir.
      let stop = AlarmButton(text: LocalizedStringResource("Tamam"), textColor: .white, systemImageName: "checkmark")
      return AlarmPresentation(
        alert: .init(title: resource, stopButton: stop, secondaryButton: open, secondaryButtonBehavior: behavior))
    }
  }

  static func sync(_ list: [AlarmArg]) async throws {
    let manager = AlarmManager.shared
    // Bu uygulamanın kurduğu tüm alarmlar iptal edilir; yenileri kurulur.
    for existing in (try? manager.alarms) ?? [] {
      try? manager.cancel(id: existing.id)
    }
    guard manager.authorizationState == .authorized else { return }
    let intent = openIntent()
    let now = Date().addingTimeInterval(60)
    for a in list {
      let date = Date(timeIntervalSince1970: a.at)
      guard date > now, let id = UUID(uuidString: a.id) else { continue }
      let attributes = AlarmAttributes<AsiAlarmMetadata>(
        presentation: presentation(title: a.title, withOpen: intent != nil),
        metadata: AsiAlarmMetadata(body: a.body),
        tintColor: .blue)
      let config = AlarmManager.AlarmConfiguration<AsiAlarmMetadata>.alarm(
        schedule: .fixed(date), attributes: attributes, stopIntent: nil, secondaryIntent: intent, sound: .default)
      do {
        _ = try await manager.schedule(id: id, configuration: config)
      } catch {
        NSLog("[asi-takvimi] alarm kurulamadı: \(error)")
        if let e = error as? AlarmManager.AlarmError, e == .maximumLimitReached { break }
      }
    }
  }
}

// MARK: - Eklenti

class NativePlugin: Plugin, EKEventEditViewDelegate {
  /// Her açılışta (idempotent): uygulama veri klasörü (DB + -wal/-shm) iCloud/bilgisayar cihaz yedeğinden
  /// hariç tutulur. Klasör düzeyindeki işaret alt dosyaları da kapsar. Klasör yoksa oluşturulur
  /// (Rust'ın `app_data_dir` yolu ile aynı: Library/Application Support/<bundle id>).
  @objc public override func load(webview: WKWebView) {
    guard let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else { return }
    let id = Bundle.main.bundleIdentifier ?? "com.zafersoftware.asitakvimi"
    var dir = base.appendingPathComponent(id, isDirectory: true)
    do {
      try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
      var values = URLResourceValues()
      values.isExcludedFromBackup = true
      try dir.setResourceValues(values)
    } catch {
      NSLog("[asi-takvimi] yedekten hariç tutma başarısız: \(error)")
    }
  }

  @objc public func alarmStatus(_ invoke: Invoke) throws {
    if #available(iOS 26.0, *) {
      invoke.resolve(StatusResponse(status: AlarmBridge.statusString(AlarmManager.shared.authorizationState)))
    } else {
      invoke.resolve(StatusResponse(status: "unsupported"))
    }
  }

  @objc public func alarmRequest(_ invoke: Invoke) throws {
    guard #available(iOS 26.0, *) else {
      invoke.resolve(StatusResponse(status: "unsupported"))
      return
    }
    Task {
      do {
        let s = try await AlarmManager.shared.requestAuthorization()
        invoke.resolve(StatusResponse(status: AlarmBridge.statusString(s)))
      } catch {
        invoke.resolve(StatusResponse(status: AlarmBridge.statusString(AlarmManager.shared.authorizationState)))
      }
    }
  }

  @objc public func syncAlarms(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(SyncAlarmsArgs.self)
    guard #available(iOS 26.0, *) else {
      invoke.resolve()
      return
    }
    Task {
      do {
        try await AlarmBridge.sync(args.alarms)
        invoke.resolve()
      } catch {
        invoke.reject("Alarmlar kurulamadı")
      }
    }
  }

  // MARK: Takvime ekle

  private var editor: EKEventEditViewController?

  @objc public func addToCalendar(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(CalendarArgs.self)
    DispatchQueue.main.async {
      let parts = args.date.split(separator: "-").compactMap { Int($0) }
      guard parts.count == 3,
        let day = Calendar.current.date(from: DateComponents(year: parts[0], month: parts[1], day: parts[2]))
      else {
        invoke.reject("Geçersiz tarih")
        return
      }
      guard let vc = invoke.presentingViewController() else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      // iOS 17+: EKEventEditViewController takvim izni istemeden, süreç dışı çalışır; kayıt kullanıcı onayıyla yapılır.
      let store = EKEventStore()
      let event = EKEvent(eventStore: store)
      event.title = args.title
      event.notes = args.description
      event.isAllDay = true
      event.startDate = Calendar.current.startOfDay(for: day)
      event.endDate = event.startDate
      if let at = args.alarmAt {
        event.addAlarm(EKAlarm(absoluteDate: Date(timeIntervalSince1970: at)))
      }
      let ctrl = EKEventEditViewController()
      ctrl.eventStore = store
      ctrl.event = event
      ctrl.editViewDelegate = self
      self.editor = ctrl
      vc.present(ctrl, animated: true)
      invoke.resolve()
    }
  }

  public func eventEditViewController(
    _ controller: EKEventEditViewController, didCompleteWith action: EKEventEditViewAction
  ) {
    controller.dismiss(animated: true)
    editor = nil
  }
}

@_cdecl("init_plugin_asi_native")
public func initPlugin() -> Plugin {
  return NativePlugin()
}
