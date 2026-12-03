import AppIntents
import Foundation
import UIKit

/// AlarmKit alarmındaki ikincil düğme: uygulamayı açıp sıradaki aşıya götürür. Hiçbir şey yazmaz.
/// App Intents üst verisi yalnızca uygulama hedefinde çıkarıldığı için niyet burada tanımlıdır;
/// yerel eklenti (plugins/native) onu aşağıdaki ObjC adıyla çalışma zamanında bulur.
struct OpenNextVaccineAlarmIntent: LiveActivityIntent {
    static var title: LocalizedStringResource = "Aşıyı aç"
    static var description = IntentDescription("Aşı Takvimi'ni açıp sıradaki aşıyı gösterir.")
    static var openAppWhenRun: Bool = true

    @MainActor
    func perform() async throws -> some IntentResult {
        // Doğrulanmış derin bağlantı akışı (voice.rs): asitakvimi://siradaki
        if let url = URL(string: "asitakvimi://siradaki") { _ = await UIApplication.shared.open(url) }
        return .result()
    }
}

@objc(AsiAlarmIntentProvider)
final class AsiAlarmIntentProvider: NSObject {
    @objc static func makeOpenIntent() -> Any? { OpenNextVaccineAlarmIntent() }
}
