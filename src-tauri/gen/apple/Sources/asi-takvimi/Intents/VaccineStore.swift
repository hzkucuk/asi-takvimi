import Foundation
import SQLite3

/// Uygulamanın SQLite dosyasını SALT OKUNUR açan küçük okuyucu (App Intents için).
/// Hiçbir yazma yapmaz: `SQLITE_OPEN_READONLY`. Veritabanı WAL modundadır; salt okuma, -wal/-shm
/// dosyaları mevcutsa ya da dizin yazılabilirse (uygulama kabında öyledir) güvenlidir.
/// Dosya yolu Tauri `app_data_dir` ile aynıdır: Library/Application Support/<bundle id>/asi_takvimi.db
enum VaccineStore {
    struct Child: Hashable { let id: Int; let name: String }
    struct Dose { let vaccineCode: String; let customName: String?; let label: String; let due: String }

    static var dbURL: URL? {
        guard let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else { return nil }
        let id = Bundle.main.bundleIdentifier ?? "com.zafersoftware.asitakvimi"
        return base.appendingPathComponent(id, isDirectory: true).appendingPathComponent("asi_takvimi.db")
    }

    private static func withDB<T>(_ body: (OpaquePointer) -> T) -> T? {
        guard let url = dbURL, FileManager.default.fileExists(atPath: url.path) else { return nil }
        var db: OpaquePointer?
        guard sqlite3_open_v2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK, let handle = db else {
            sqlite3_close(db)
            return nil
        }
        defer { sqlite3_close(handle) }
        sqlite3_busy_timeout(handle, 2000)
        return body(handle)
    }

    private static func text(_ st: OpaquePointer?, _ col: Int32) -> String? {
        guard let c = sqlite3_column_text(st, col) else { return nil }
        return String(cString: c)
    }

    static func children() -> [Child] {
        withDB { db in
            var st: OpaquePointer?
            guard sqlite3_prepare_v2(db, "SELECT id,name FROM children ORDER BY id", -1, &st, nil) == SQLITE_OK else { return [] }
            defer { sqlite3_finalize(st) }
            var out: [Child] = []
            while sqlite3_step(st) == SQLITE_ROW {
                out.append(Child(id: Int(sqlite3_column_int64(st, 0)), name: text(st, 1) ?? ""))
            }
            return out
        } ?? []
    }

    /// Bekleyen (planned/postponed) dozlar, vade tarihine göre.
    static func pendingDoses(childID: Int) -> [Dose] {
        withDB { db in
            var st: OpaquePointer?
            let sql = "SELECT vaccine_code,custom_name,dose_label,due_date FROM doses WHERE child_id=?1 AND status IN ('planned','postponed') ORDER BY due_date,id"
            guard sqlite3_prepare_v2(db, sql, -1, &st, nil) == SQLITE_OK else { return [] }
            defer { sqlite3_finalize(st) }
            sqlite3_bind_int64(st, 1, Int64(childID))
            var out: [Dose] = []
            while sqlite3_step(st) == SQLITE_ROW {
                out.append(Dose(vaccineCode: text(st, 0) ?? "", customName: text(st, 1), label: text(st, 2) ?? "", due: text(st, 3) ?? ""))
            }
            return out
        } ?? []
    }
}

/// Aşı görünen adları: `vaccine_code` → kısa ad. Katalog JSON'u (src-tauri/data) uygulama paketine
/// kaynak olarak eklenir; tek doğruluk kaynağı Rust'ın kullandığı dosyadır (kopya yok).
enum VaccineNames {
    private struct Catalog: Decodable { struct V: Decodable { let kod: String; let kisa_ad: String }; let asilar: [V] }

    static let table: [String: String] = {
        guard let url = Bundle.main.url(forResource: "tr-takvim-2026-09", withExtension: "json"),
              let data = try? Data(contentsOf: url),
              let cat = try? JSONDecoder().decode(Catalog.self, from: data) else { return [:] }
        return Dictionary(cat.asilar.map { ($0.kod, $0.kisa_ad) }, uniquingKeysWith: { a, _ in a })
    }()

    static func display(_ d: VaccineStore.Dose) -> String {
        let name = d.customName ?? table[d.vaccineCode] ?? d.vaccineCode
        return "\(name) \(doseLabel(d.label))"
    }

    /// Veritabanındaki Türkçe doz etiketini sistem diline çevirir ("1. doz", "Rapel", "Ek doz", "Tek doz");
    /// tanınmayan etiketler olduğu gibi (küçük harfle) kalır.
    static func doseLabel(_ raw: String) -> String {
        let tr = Locale(identifier: "tr_TR")
        let l = raw.trimmingCharacters(in: .whitespaces).lowercased(with: tr)
        if l.hasSuffix(". doz"), let n = Int(l.dropLast(5)) { return String(localized: "\(n). doz") }
        switch l {
        case "rapel": return String(localized: "rapel")
        case "ek doz": return String(localized: "ek doz")
        case "tek doz": return String(localized: "tek doz")
        default: return l
        }
    }
}
