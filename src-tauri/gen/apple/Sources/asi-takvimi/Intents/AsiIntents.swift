import AppIntents
import Foundation
import UIKit

struct ChildEntity: AppEntity {
    static var typeDisplayRepresentation: TypeDisplayRepresentation = "Çocuk"
    static var defaultQuery = ChildQuery()

    var id: Int
    var name: String

    var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }
}

struct ChildQuery: EntityStringQuery {
    func entities(for identifiers: [Int]) async throws -> [ChildEntity] {
        VaccineStore.children().filter { identifiers.contains($0.id) }.map { ChildEntity(id: $0.id, name: $0.name) }
    }

    func suggestedEntities() async throws -> [ChildEntity] {
        VaccineStore.children().map { ChildEntity(id: $0.id, name: $0.name) }
    }

    /// Türkçe büyük/küçük harf duyarsız eşleşme (tr-TR: İ→i, I→ı).
    func entities(matching string: String) async throws -> [ChildEntity] {
        let tr = Locale(identifier: "tr_TR")
        let key = string.trimmingCharacters(in: .whitespaces).lowercased(with: tr)
        return VaccineStore.children()
            .filter { $0.name.lowercased(with: tr).contains(key) }
            .map { ChildEntity(id: $0.id, name: $0.name) }
    }
}

/// Salt okunur: uygulamayı açmadan sesli yanıt verir. Çocuk sağlık verisi olduğundan
/// kilitli cihazda çalışmaz (cihaz kilidi açılmadan Siri bu yanıtı vermez).
struct NextVaccineIntent: AppIntent {
    static var title: LocalizedStringResource = "Sıradaki aşı"
    static var description = IntentDescription("Çocuğun sıradaki aşısını söyler.")
    static var authenticationPolicy: IntentAuthenticationPolicy = .requiresLocalDeviceAuthentication

    @Parameter(title: "Çocuk")
    var child: ChildEntity?

    func perform() async throws -> some IntentResult & ProvidesDialog {
        let all = VaccineStore.children()
        if all.isEmpty { return .result(dialog: "Henüz kayıtlı çocuk yok.") }
        let target: VaccineStore.Child
        if let c = child, let found = all.first(where: { $0.id == c.id }) {
            target = found
        } else if all.count == 1 {
            target = all[0]
        } else {
            throw $child.needsValueError("Hangi çocuk için?")
        }
        let text = NextVaccineSpeech.sentence(child: target.name, doses: VaccineStore.pendingDoses(childID: target.id))
        return .result(dialog: IntentDialog(stringLiteral: text))
    }
}

/// Uygulamayı açıp kayıt sayfasını önceden doldurur. Hiçbir şey yazmaz: kayıt kullanıcı "Kaydet"e basınca olur.
struct RecordVaccineIntent: AppIntent {
    static var title: LocalizedStringResource = "Aşı kaydet"
    static var description = IntentDescription("Aşı Takvimi'ni açar ve aşı kaydı sayfasını hazırlar.")
    static var openAppWhenRun: Bool = true

    @Parameter(title: "Çocuk")
    var child: ChildEntity?

    @MainActor
    func perform() async throws -> some IntentResult {
        // openAppWhenRun uygulamayı öne getirir (iOS 17+); kendi şemamızı açarak Rust tarafındaki
        // doğrulanmış derin bağlantı akışına yönlendiririz (OpenURLIntent iOS 18+ olduğundan kullanılmaz).
        var s = "asitakvimi://kaydet"
        if let c = child { s += "?cocuk=\(c.id)" }
        if let url = URL(string: s) { _ = await UIApplication.shared.open(url) }
        return .result()
    }
}

struct AsiShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: NextVaccineIntent(),
            phrases: [
                "\(.applicationName) sıradaki aşı",
                "\(.applicationName) ile \(\.$child) için sıradaki aşı",
            ],
            shortTitle: "Sıradaki aşı",
            systemImageName: "syringe"
        )
        AppShortcut(
            intent: RecordVaccineIntent(),
            phrases: [
                "\(.applicationName) aşı kaydet",
                "\(.applicationName) ile \(\.$child) aşısını kaydet",
            ],
            shortTitle: "Aşı kaydet",
            systemImageName: "checkmark.circle"
        )
    }
}
