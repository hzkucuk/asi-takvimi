import Foundation

/// "Sıradaki aşı" yanıt metni. Türkçe iyelik eki üretilmez: "Defne için …".
/// Cümle kalıpları Localizable.xcstrings'te (tr/en/ar); dil, sistem dilidir (Siri yanıtı da öyle).
enum NextVaccineSpeech {
    static let tr = Locale(identifier: "tr_TR")

    static func isoToday(_ now: Date = Date()) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "yyyy-MM-dd"
        return f.string(from: now)
    }

    /// "14 Aralık" (başka yıldaysa "14 Aralık 2027").
    static func dateText(_ iso: String, now: Date = Date()) -> String {
        let p = DateFormatter()
        p.locale = Locale(identifier: "en_US_POSIX")
        p.dateFormat = "yyyy-MM-dd"
        guard let d = p.date(from: iso) else { return iso }
        let cal = Calendar.current
        let f = DateFormatter()
        f.locale = Locale(identifier: Bundle.main.preferredLocalizations.first ?? "tr")
        f.dateFormat = cal.component(.year, from: d) == cal.component(.year, from: now) ? "d MMMM" : "d MMMM yyyy"
        return f.string(from: d)
    }

    static func sentence(child: String, doses: [VaccineStore.Dose], today: String = isoToday(), now: Date = Date()) -> String {
        let overdue = doses.filter { $0.due < today }
        let upcoming = doses.filter { $0.due >= today }
        if overdue.isEmpty && upcoming.isEmpty { return String(localized: "\(child) için bekleyen aşı yok.") }
        var parts: [String] = []
        if let first = overdue.first {
            let what = "\(VaccineNames.display(first)), \(dateText(first.due, now: now))"
            parts.append(overdue.count == 1
                ? String(localized: "\(child) için gecikmiş aşı var: \(what).")
                : String(localized: "\(child) için \(overdue.count) gecikmiş aşı var; en eskisi \(what)."))
        }
        if let next = upcoming.first {
            let what = "\(VaccineNames.display(next)), \(dateText(next.due, now: now))"
            parts.append(overdue.isEmpty ? String(localized: "\(child) için sıradaki aşı \(what).") : String(localized: "Sıradaki aşı \(what)."))
        }
        return parts.joined(separator: " ")
    }
}
