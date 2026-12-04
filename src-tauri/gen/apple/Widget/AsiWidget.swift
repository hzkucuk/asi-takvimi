import SwiftUI
import WidgetKit

// Ana ekran ve kilit ekranı widget'ları. Veri uygulamadan (widgetUpdate) App Group UserDefaults'a JSON olarak yazılır;
// metinlerin hepsi JSON'dadır (widget'ın kendi i18n'i yoktur). "Kalan gün" her çizimde dueDate'ten yeniden hesaplanır.

enum Palette {
  static let cobalt = Color(red: 0x0B / 255, green: 0x1E / 255, blue: 0x66 / 255)
  static let brass = Color(red: 0xE8 / 255, green: 0xB8 / 255, blue: 0x4A / 255)
  static let coral = Color(red: 0xFF / 255, green: 0x8E / 255, blue: 0x6E / 255)
}

// MARK: - Veri

struct WidgetItem: Decodable {
  var childName: String = ""
  var color: String?
  var vaccineShort: String = ""
  var doseLabel: String = ""
  var dueDate: String = ""

  enum CodingKeys: String, CodingKey { case childName, color, vaccineShort, doseLabel, dueDate }

  init(from d: Decoder) throws {
    let c = try d.container(keyedBy: CodingKeys.self)
    childName = try c.decodeIfPresent(String.self, forKey: .childName) ?? ""
    color = try c.decodeIfPresent(String.self, forKey: .color)
    vaccineShort = try c.decodeIfPresent(String.self, forKey: .vaccineShort) ?? ""
    doseLabel = try c.decodeIfPresent(String.self, forKey: .doseLabel) ?? ""
    dueDate = try c.decodeIfPresent(String.self, forKey: .dueDate) ?? ""
  }
}

struct WidgetData: Decodable {
  var title: String = String(localized: "Aşı Takvimi")
  var emptyText: String = String(localized: "Yaklaşan aşı yok")
  var lateText: String = String(localized: "Gecikti")
  var nextText: String = String(localized: "Sıradaki")
  var todayText: String = String(localized: "Bugün")
  var tomorrowText: String = String(localized: "Yarın")
  /// "{n}" yer tutucusu kalan gün sayısıyla değişir.
  var inDaysText: String = String(localized: "{n} gün")
  var lateDaysText: String = String(localized: "{n} gün gecikti")
  /// true: bildirimlerde "içeriği gizle" açık; ad/renk gösterilmez (ön yüz childName'i de boş gönderir).
  var hidden: Bool = false
  var items: [WidgetItem] = []

  enum CodingKeys: String, CodingKey {
    case title, emptyText, lateText, nextText, todayText, tomorrowText, inDaysText, lateDaysText, hidden, items
  }

  init() {}

  init(from d: Decoder) throws {
    let c = try d.container(keyedBy: CodingKeys.self)
    func s(_ k: CodingKeys, _ def: String) -> String { ((try? c.decodeIfPresent(String.self, forKey: k)) ?? nil) ?? def }
    title = s(.title, title)
    emptyText = s(.emptyText, emptyText)
    lateText = s(.lateText, lateText)
    nextText = s(.nextText, nextText)
    todayText = s(.todayText, todayText)
    tomorrowText = s(.tomorrowText, tomorrowText)
    inDaysText = s(.inDaysText, inDaysText)
    lateDaysText = s(.lateDaysText, lateDaysText)
    hidden = ((try? c.decodeIfPresent(Bool.self, forKey: .hidden)) ?? nil) ?? false
    items = ((try? c.decodeIfPresent([WidgetItem].self, forKey: .items)) ?? nil) ?? []
  }

  static func load() -> WidgetData? {
    guard let json = UserDefaults(suiteName: "group.com.zafersoftware.asitakvimi")?.string(forKey: "widget.json"),
      let data = json.data(using: .utf8)
    else { return nil }
    return try? JSONDecoder().decode(WidgetData.self, from: data)
  }
}

/// Çizim anına göre hesaplanmış satır.
struct Row: Identifiable {
  let id: Int
  let item: WidgetItem
  let days: Int
  /// Gösterilecek çocuk adı; gizliyse ya da boşsa "" (ad ve renk etiketi çizilmez).
  var name: String = ""
  var late: Bool { days < 0 }
  var accent: Color { late ? Palette.coral : Palette.brass }
}

enum Calc {
  static let parser: DateFormatter = {
    let f = DateFormatter()
    f.calendar = Calendar(identifier: .gregorian)
    f.locale = Locale(identifier: "en_US_POSIX")
    f.dateFormat = "yyyy-MM-dd"
    return f
  }()

  static func rows(_ data: WidgetData, now: Date) -> [Row] {
    let cal = Calendar.current
    let today = cal.startOfDay(for: now)
    return data.items.enumerated().compactMap { i, it -> Row? in
      guard let due = parser.date(from: it.dueDate) else { return nil }
      let d = cal.dateComponents([.day], from: today, to: cal.startOfDay(for: due)).day ?? 0
      return Row(id: i, item: it, days: d, name: data.hidden ? "" : it.childName.trimmingCharacters(in: .whitespaces))
    }.sorted { $0.days < $1.days }
  }

  static func dayText(_ r: Row, _ data: WidgetData) -> String {
    switch r.days {
    case ..<0: return data.lateDaysText.replacingOccurrences(of: "{n}", with: "\(-r.days)")
    case 0: return data.todayText
    case 1: return data.tomorrowText
    default: return data.inDaysText.replacingOccurrences(of: "{n}", with: "\(r.days)")
    }
  }

  static func color(_ hex: String?) -> Color {
    guard var h = hex?.trimmingCharacters(in: .whitespaces), !h.isEmpty else { return Palette.brass }
    if h.hasPrefix("#") { h.removeFirst() }
    guard h.count == 6, let v = UInt32(h, radix: 16) else { return Palette.brass }
    return Color(red: Double((v >> 16) & 0xFF) / 255, green: Double((v >> 8) & 0xFF) / 255, blue: Double(v & 0xFF) / 255)
  }
}

// MARK: - Zaman çizelgesi

struct AsiEntry: TimelineEntry {
  let date: Date
  let data: WidgetData?
}

struct AsiProvider: TimelineProvider {
  func placeholder(in context: Context) -> AsiEntry { AsiEntry(date: Date(), data: Self.sample()) }

  func getSnapshot(in context: Context, completion: @escaping (AsiEntry) -> Void) {
    completion(AsiEntry(date: Date(), data: context.isPreview ? Self.sample() : WidgetData.load()))
  }

  func getTimeline(in context: Context, completion: @escaping (Timeline<AsiEntry>) -> Void) {
    let data = WidgetData.load()
    let cal = Calendar.current
    let now = Date()
    // Veri günlerce eski kalabilir: "kalan gün" her gece yarısı yeniden hesaplansın diye
    // önümüzdeki 14 gece yarısı için ayrı girdi üretilir; sonunda zaman çizelgesi yenilenir.
    var entries = [AsiEntry(date: now, data: data)]
    var midnight = cal.startOfDay(for: now)
    for _ in 0..<14 {
      midnight = cal.date(byAdding: .day, value: 1, to: midnight) ?? midnight.addingTimeInterval(86400)
      entries.append(AsiEntry(date: midnight, data: data))
    }
    completion(Timeline(entries: entries, policy: .after(entries.last?.date ?? now.addingTimeInterval(86400))))
  }

  static func sample() -> WidgetData {
    var d = WidgetData()
    let due = Calendar.current.date(byAdding: .day, value: 5, to: Date()) ?? Date()
    let past = Calendar.current.date(byAdding: .day, value: -2, to: Date()) ?? Date()
    func item(_ n: String, _ v: String, _ dose: String, _ date: Date, _ c: String) -> WidgetItem {
      var i = try! JSONDecoder().decode(WidgetItem.self, from: "{}".data(using: .utf8)!)
      i.childName = n; i.vaccineShort = v; i.doseLabel = dose; i.color = c
      i.dueDate = Calc.parser.string(from: date)
      return i
    }
    d.items = [item("Defne", "KKK", String(localized: "1. doz"), past, "#FF8E6E"),
      item("Defne", "Hepatit A", String(localized: "2. doz"), due, "#E8B84A"),
      item("Can", "DaBT-İPA", String(localized: "4. doz"), due, "#7FB2FF")]
    return d
  }
}

// MARK: - Görünümler

struct Chip: View {
  let text: String
  let color: Color
  var body: some View {
    Text(text)
      .font(.system(size: 12, weight: .heavy, design: .rounded))
      .foregroundStyle(Palette.cobalt)
      .padding(.horizontal, 8).padding(.vertical, 3)
      .background(color, in: Capsule())
      .lineLimit(1).minimumScaleFactor(0.7)
  }
}

struct EmptyState: View {
  let text: String
  var body: some View {
    VStack(spacing: 6) {
      Image(systemName: "checkmark.seal.fill").font(.title2).foregroundStyle(Palette.brass)
      Text(text).font(.system(.footnote, design: .rounded, weight: .bold)).multilineTextAlignment(.center)
    }
    .foregroundStyle(.white)
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}

struct SmallView: View {
  let data: WidgetData
  let now: Date
  var body: some View {
    if let r = Calc.rows(data, now: now).first {
      VStack(alignment: .leading, spacing: 4) {
        if !r.name.isEmpty {
          HStack(spacing: 5) {
            Circle().fill(Calc.color(r.item.color)).frame(width: 9, height: 9)
            Text(r.name).font(.system(size: 13, weight: .bold, design: .rounded)).lineLimit(1)
          }
        }
        Text(r.late ? data.lateText : data.nextText)
          .font(.system(size: 11, weight: .heavy, design: .rounded)).foregroundStyle(r.accent).textCase(.uppercase)
        Spacer(minLength: 0)
        Text(r.item.vaccineShort)
          .font(.system(size: 22, weight: .heavy, design: .rounded)).lineLimit(2).minimumScaleFactor(0.6)
        Text(r.item.doseLabel).font(.system(size: 12, weight: .semibold, design: .rounded)).opacity(0.8).lineLimit(1)
        Chip(text: Calc.dayText(r, data), color: r.accent)
      }
      .foregroundStyle(.white)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    } else {
      EmptyState(text: data.emptyText)
    }
  }
}

struct MediumView: View {
  let data: WidgetData
  let now: Date
  var body: some View {
    let rows = Array(Calc.rows(data, now: now).prefix(3))
    if rows.isEmpty {
      EmptyState(text: data.emptyText)
    } else {
      VStack(alignment: .leading, spacing: 7) {
        Text(data.title).font(.system(size: 11, weight: .heavy, design: .rounded)).foregroundStyle(Palette.brass)
          .textCase(.uppercase)
        ForEach(rows) { r in
          HStack(spacing: 8) {
            if !r.name.isEmpty {
              Circle().fill(Calc.color(r.item.color)).frame(width: 10, height: 10)
            }
            VStack(alignment: .leading, spacing: 0) {
              Text(r.item.vaccineShort).font(.system(size: 15, weight: .heavy, design: .rounded)).lineLimit(1)
              Text(r.name.isEmpty ? r.item.doseLabel : "\(r.name) · \(r.item.doseLabel)")
                .font(.system(size: 11, weight: .semibold, design: .rounded)).opacity(0.75).lineLimit(1)
            }
            Spacer(minLength: 4)
            Chip(text: Calc.dayText(r, data), color: r.accent)
          }
        }
        Spacer(minLength: 0)
      }
      .foregroundStyle(.white)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
  }
}

struct RectangularView: View {
  let data: WidgetData
  let now: Date
  var body: some View {
    if let r = Calc.rows(data, now: now).first {
      VStack(alignment: .leading, spacing: 1) {
        // Kilit ekranı widget'ı kilit açılmadan görünür: ÇOCUK ADI HİÇBİR ZAMAN gösterilmez.
        Text(r.late ? data.lateText : data.nextText)
          .font(.system(size: 12, weight: .bold, design: .rounded)).lineLimit(1)
        Text("\(r.item.vaccineShort) · \(r.item.doseLabel)").font(.system(size: 16, weight: .heavy, design: .rounded)).lineLimit(1)
        Text(Calc.dayText(r, data)).font(.system(size: 12, weight: .semibold, design: .rounded)).lineLimit(1)
      }
      .frame(maxWidth: .infinity, alignment: .leading)
    } else {
      Text(data.emptyText).font(.system(size: 13, weight: .bold, design: .rounded))
    }
  }
}

struct CircularView: View {
  let data: WidgetData
  let now: Date
  var body: some View {
    if let r = Calc.rows(data, now: now).first {
      VStack(spacing: -2) {
        Text("\(abs(r.days))").font(.system(size: 24, weight: .heavy, design: .rounded)).minimumScaleFactor(0.6)
        Image(systemName: r.late ? "exclamationmark" : "syringe.fill").font(.system(size: 10, weight: .bold))
      }
    } else {
      Image(systemName: "checkmark").font(.system(size: 20, weight: .heavy))
    }
  }
}

struct AsiWidgetView: View {
  @Environment(\.widgetFamily) var family
  let entry: AsiEntry

  var body: some View {
    let data = entry.data ?? WidgetData()
    Group {
      switch family {
      case .systemSmall: SmallView(data: data, now: entry.date)
      case .accessoryRectangular: RectangularView(data: data, now: entry.date)
      case .accessoryCircular: CircularView(data: data, now: entry.date)
      default: MediumView(data: data, now: entry.date)
      }
    }
    .widgetURL(URL(string: "asitakvimi://bugun"))
    .containerBackground(for: .widget) {
      switch family {
      case .accessoryRectangular, .accessoryCircular: AccessoryWidgetBackground()
      default: Palette.cobalt
      }
    }
  }
}

@main
struct AsiWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "AsiWidget", provider: AsiProvider()) { entry in
      AsiWidgetView(entry: entry)
    }
    .configurationDisplayName(LocalizedStringResource("Sıradaki aşı"))
    .description(LocalizedStringResource("Yaklaşan ve geciken aşıları bir bakışta gösterir."))
    .supportedFamilies([.systemSmall, .systemMedium, .accessoryRectangular, .accessoryCircular])
  }
}
