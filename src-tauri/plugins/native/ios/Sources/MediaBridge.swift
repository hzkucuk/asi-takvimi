import Foundation
import PhotosUI
import Tauri
import UIKit
import UniformTypeIdentifiers
import Vision
import VisionKit
import WebKit

// Fotoğraf yakalama (belge tarama / seçici), PDF üretimi, dosya paylaşma ve widget verisi.
// Hepsi NativePlugin'in uzantısıdır; JS'e Rust komutları üzerinden açılır (bkz. plugins/native/src/lib.rs).

// MARK: - Veri tipleri

struct PageOut: Encodable {
  let mainPath: String
  let syncPath: String
  let width: Int
  let height: Int
}

struct PagesOut: Encodable {
  /// Boş dizi = kullanıcı vazgeçti.
  let pages: [PageOut]
}

struct PathOut: Encodable {
  let path: String
}

struct OcrArgs: Decodable {
  let path: String
  /// Okumadan sonra silinecek kardeş dosya (sayfanın eşitleme kopyası).
  let remove: String?
}

struct HtmlPdfArgs: Decodable {
  let html: String
  let fileName: String
}

struct ShareFileArgs: Decodable {
  let path: String
  let mime: String
  let title: String
}

struct WidgetArgs: Decodable {
  let json: String
}

enum MediaError: Error {
  case message(String)
}

// MARK: - Önbellek

enum AsiCache {
  static let appGroup = "group.com.zafersoftware.asitakvimi"
  static let widgetKey = "widget.json"

  static var root: URL {
    FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0]
  }

  /// PDF çıktıları (paylaşılabilir klasör). Rust'ın giden eşitleme dosyaları ise `sync-out/` altındadır.
  static var pdf: URL {
    let dir = root.appendingPathComponent("asi-pdf", isDirectory: true)
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
  }

  /// Fotoğraf çıktıları. Hassas veri: bir günden eski dosyalar her çağrıda silinir.
  static var media: URL {
    let dir = root.appendingPathComponent("asi-media", isDirectory: true)
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
  }

  static func prune() {
    let fm = FileManager.default
    let limit = Date().addingTimeInterval(-24 * 3600)
    for dir in [media, pdf] {
      for url in (try? fm.contentsOfDirectory(at: dir, includingPropertiesForKeys: [.contentModificationDateKey])) ?? [] {
        let m = (try? url.resourceValues(forKeys: [.contentModificationDateKey]))?.contentModificationDate ?? Date()
        if m < limit { try? fm.removeItem(at: url) }
      }
    }
  }

  /// Yalnızca PDF ve giden eşitleme klasörlerindeki dosyalar paylaşılabilir (sync-in, fotoğraflar, veritabanı değil).
  static func isShareable(_ path: String) -> Bool {
    // Tauri'nin app_cache_dir'i (Rust'ın sync-out yazdığı yer) Caches altındadır; ayrı bir kök olabilir.
    let real = URL(fileURLWithPath: path).resolvingSymlinksInPath().path
    guard real.contains("/Library/Caches/") || real.hasPrefix(root.resolvingSymlinksInPath().path + "/") else { return false }
    return real.contains("/asi-pdf/") || real.contains("/sync-out/")
  }

  /// Yol, önbellek klasörünün içinde mi (sembolik bağlantılar çözülerek)?
  static func isInsideCache(_ path: String) -> Bool {
    let base = root.resolvingSymlinksInPath().path + "/"
    return URL(fileURLWithPath: path).resolvingSymlinksInPath().path.hasPrefix(base)
  }
}

// MARK: - Görüntü işleme

enum ImagePipeline {
  static let mainEdge: CGFloat = 1600
  static let syncEdge: CGFloat = 1200
  static let mainBytes = 3 * 1024 * 1024
  static let syncBytes = 600 * 1024

  /// EXIF yönünü piksellere işler ve uzun kenarı `maxEdge`'e indirir (büyütmez).
  static func rendered(_ image: UIImage, maxEdge: CGFloat) -> UIImage {
    let pw = image.size.width * image.scale
    let ph = image.size.height * image.scale
    let k = min(1, maxEdge / max(pw, ph))
    let size = CGSize(width: max(1, (pw * k).rounded()), height: max(1, (ph * k).rounded()))
    let fmt = UIGraphicsImageRendererFormat()
    fmt.scale = 1
    fmt.opaque = true
    return UIGraphicsImageRenderer(size: size, format: fmt).image { ctx in
      UIColor.white.setFill()
      ctx.fill(CGRect(origin: .zero, size: size))
      image.draw(in: CGRect(origin: .zero, size: size))  // draw(in:) imageOrientation'ı uygular
    }
  }

  /// Kaliteyi adım adım düşürür; sınır yine aşılırsa boyutu küçültüp yeniden dener.
  static func encode(_ image: UIImage, quality: CGFloat, limit: Int) -> (Data, UIImage) {
    var img = image
    var q = quality
    while true {
      if let d = img.jpegData(compressionQuality: q), d.count <= limit || (q <= 0.3 && img.size.width < 400) {
        return (d, img)
      }
      if q > 0.31 {
        q = max(0.3, q - 0.08)
      } else {
        img = rendered(img, maxEdge: max(img.size.width, img.size.height) * 0.85)
        q = quality
      }
    }
  }

  static func process(_ source: UIImage) throws -> PageOut {
    let main = rendered(source, maxEdge: mainEdge)
    let (mainData, mainImg) = encode(main, quality: 0.82, limit: mainBytes)
    let syncSrc = max(main.size.width, main.size.height) > syncEdge ? rendered(main, maxEdge: syncEdge) : main
    let (syncData, _) = encode(syncSrc, quality: 0.7, limit: syncBytes)
    let id = UUID().uuidString
    let mainURL = AsiCache.media.appendingPathComponent("foto-\(id).jpg")
    let syncURL = AsiCache.media.appendingPathComponent("foto-\(id)-s.jpg")
    try mainData.write(to: mainURL, options: .atomic)
    try syncData.write(to: syncURL, options: .atomic)
    return PageOut(
      mainPath: mainURL.path, syncPath: syncURL.path, width: Int(mainImg.size.width), height: Int(mainImg.size.height))
  }
}

// MARK: - Sunum yardımcıları (delegeleri canlı tutar)

final class MediaCoordinator: NSObject, VNDocumentCameraViewControllerDelegate, PHPickerViewControllerDelegate {
  static let shared = MediaCoordinator()

  private var invoke: Invoke?

  func scan(_ invoke: Invoke, from vc: UIViewController) {
    guard VNDocumentCameraViewController.isSupported else {
      invoke.reject("Belge tarayıcı bu cihazda yok", code: "scanner_unavailable")
      return
    }
    self.invoke = invoke
    let cam = VNDocumentCameraViewController()
    cam.delegate = self
    vc.present(cam, animated: true)
  }

  func pick(_ invoke: Invoke, from vc: UIViewController) {
    self.invoke = invoke
    var cfg = PHPickerConfiguration()
    cfg.filter = .images
    cfg.selectionLimit = 1
    let picker = PHPickerViewController(configuration: cfg)
    picker.delegate = self
    vc.present(picker, animated: true)
  }

  private func finish(_ block: (Invoke) -> Void) {
    guard let inv = invoke else { return }
    invoke = nil
    block(inv)
  }

  // VisionKit
  func documentCameraViewControllerDidCancel(_ controller: VNDocumentCameraViewController) {
    controller.dismiss(animated: true)
    finish { $0.resolve(PagesOut(pages: [])) }
  }

  func documentCameraViewController(_ controller: VNDocumentCameraViewController, didFailWithError error: Error) {
    controller.dismiss(animated: true)
    finish { $0.reject("Tarama başarısız") }
  }

  func documentCameraViewController(
    _ controller: VNDocumentCameraViewController, didFinishWith scan: VNDocumentCameraScan
  ) {
    controller.dismiss(animated: true)
    let images = (0..<scan.pageCount).map { scan.imageOfPage(at: $0) }
    DispatchQueue.global(qos: .userInitiated).async {
      AsiCache.prune()
      do {
        let pages = try images.map { try ImagePipeline.process($0) }
        DispatchQueue.main.async { self.finish { $0.resolve(PagesOut(pages: pages)) } }
      } catch {
        DispatchQueue.main.async { self.finish { $0.reject("Fotoğraf kaydedilemedi") } }
      }
    }
  }

  // PHPicker
  func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
    picker.dismiss(animated: true)
    guard let provider = results.first?.itemProvider else {
      finish { $0.resolve(PagesOut(pages: [])) }
      return
    }
    provider.loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { data, _ in
      DispatchQueue.global(qos: .userInitiated).async {
        AsiCache.prune()
        guard let data = data, let img = UIImage(data: data), let page = try? ImagePipeline.process(img) else {
          DispatchQueue.main.async { self.finish { $0.reject("Fotoğraf okunamadı") } }
          return
        }
        DispatchQueue.main.async { self.finish { $0.resolve(PagesOut(pages: [page])) } }
      }
    }
  }
}

// MARK: - HTML -> PDF

final class PdfJob: NSObject, WKNavigationDelegate {
  private var holder: [PdfJob] = []
  private static var running: [PdfJob] = []

  private let web: WKWebView
  private let target: URL
  private let invoke: Invoke
  private var done = false

  static let paper = CGRect(x: 0, y: 0, width: 595.2, height: 841.8)  // A4, pt

  init(html: String, target: URL, invoke: Invoke, host: UIView) {
    let cfg = WKWebViewConfiguration()
    cfg.defaultWebpagePreferences.allowsContentJavaScript = false  // kendi içinde tam HTML: betik gerekmez
    web = WKWebView(frame: PdfJob.paper, configuration: cfg)
    self.target = target
    self.invoke = invoke
    super.init()
    web.navigationDelegate = self
    web.alpha = 0.01
    web.isUserInteractionEnabled = false
    host.insertSubview(web, at: 0)
    PdfJob.running.append(self)
    web.loadHTMLString(html, baseURL: nil)
    DispatchQueue.main.asyncAfter(deadline: .now() + 20) { [weak self] in self?.fail("PDF zaman aşımı") }
  }

  func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
    // Yazı tipleri/görseller otursun.
    DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { [weak self] in self?.render() }
  }

  func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) { fail("PDF hazırlanamadı") }
  func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
    fail("PDF hazırlanamadı")
  }

  private func render() {
    guard !done else { return }
    let r = UIPrintPageRenderer()
    r.addPrintFormatter(web.viewPrintFormatter(), startingAtPageAt: 0)
    let inset = PdfJob.paper.insetBy(dx: 28, dy: 28)
    r.setValue(PdfJob.paper, forKey: "paperRect")
    r.setValue(inset, forKey: "printableRect")
    let data = NSMutableData()
    UIGraphicsBeginPDFContextToData(data, PdfJob.paper, nil)
    r.prepare(forDrawingPages: NSRange(location: 0, length: max(1, r.numberOfPages)))
    for i in 0..<max(1, r.numberOfPages) {
      UIGraphicsBeginPDFPage()
      r.drawPage(at: i, in: UIGraphicsGetPDFContextBounds())
    }
    UIGraphicsEndPDFContext()
    do {
      try (data as Data).write(to: target, options: .atomic)
      finish { $0.resolve(PathOut(path: self.target.path)) }
    } catch {
      fail("PDF yazılamadı")
    }
  }

  private func fail(_ msg: String) {
    finish { $0.reject(msg) }
  }

  private func finish(_ block: (Invoke) -> Void) {
    guard !done else { return }
    done = true
    web.removeFromSuperview()
    PdfJob.running.removeAll { $0 === self }
    block(invoke)
  }
}

// MARK: - NativePlugin komutları

extension NativePlugin {
  @objc public func scanDocument(_ invoke: Invoke) throws {
    DispatchQueue.main.async {
      guard let vc = invoke.presentingViewController() else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      MediaCoordinator.shared.scan(invoke, from: vc)
    }
  }

  /// Kâğıt aşı kartı: uygulamanın önbelleğindeki JPEG'deki yazıyı telefonda okur (Vision, ağ yok).
  /// Satırlar sol üst köşeye göre 0..1 konumla döner.
  @objc public func recognizeText(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(OcrArgs.self)
    let url = URL(fileURLWithPath: args.path).standardizedFileURL.resolvingSymlinksInPath()
    let dir = AsiCache.media.standardizedFileURL.resolvingSymlinksInPath().path + "/"
    guard url.path.hasPrefix(dir), FileManager.default.fileExists(atPath: url.path),
          let img = UIImage(contentsOfFile: url.path), let cg = img.cgImage else {
      invoke.reject("Dosya bulunamadı")
      return
    }
    DispatchQueue.global(qos: .userInitiated).async {
      // Kart fotoğrafı yalnız okumak içindir: okuma bitince silinir.
      defer {
        try? FileManager.default.removeItem(at: url)
        if let r = args.remove {
          let extra = URL(fileURLWithPath: r).standardizedFileURL.resolvingSymlinksInPath()
          if extra.path.hasPrefix(dir) { try? FileManager.default.removeItem(at: extra) }
        }
      }
      let req = VNRecognizeTextRequest()
      req.recognitionLevel = .accurate
      // Tarih ve kısaltmalar (KKK, BCG) sözlükle "düzeltilmesin".
      req.usesLanguageCorrection = false
      let wanted = ["tr-TR", "en-US"]
      if let ok = try? req.supportedRecognitionLanguages() {
        let langs = wanted.filter { ok.contains($0) }
        if !langs.isEmpty { req.recognitionLanguages = langs }
      }
      let handler = VNImageRequestHandler(cgImage: cg, orientation: CGImagePropertyOrientation(img.imageOrientation), options: [:])
      do {
        try handler.perform([req])
        var lines: [[String: Any]] = []
        for o in req.results ?? [] {
          guard let c = o.topCandidates(1).first else { continue }
          let r = o.boundingBox  // sol alt köken, 0..1
          lines.append(["text": c.string, "x": r.minX, "y": 1 - r.maxY, "w": r.width, "h": r.height])
        }
        invoke.resolve(["lines": lines])
      } catch {
        invoke.reject("Yazı okunamadı")
      }
    }
  }

  @objc public func pickImage(_ invoke: Invoke) throws {
    DispatchQueue.main.async {
      guard let vc = invoke.presentingViewController() else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      MediaCoordinator.shared.pick(invoke, from: vc)
    }
  }

  @objc public func htmlToPdf(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(HtmlPdfArgs.self)
    DispatchQueue.main.async {
      guard let vc = invoke.presentingViewController() else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      AsiCache.prune()
      // Rust dosya adını zaten arındırdı; yine de yalnızca son bileşen alınır.
      let name = (args.fileName as NSString).lastPathComponent
      let target = AsiCache.pdf.appendingPathComponent(name.isEmpty ? "asi-karti.pdf" : name)
      _ = PdfJob(html: args.html, target: target, invoke: invoke, host: vc.view)
    }
  }

  @objc public func shareFile(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ShareFileArgs.self)
    guard AsiCache.isShareable(args.path), FileManager.default.fileExists(atPath: args.path) else {
      invoke.reject("Dosya paylaşılamaz")
      return
    }
    DispatchQueue.main.async {
      guard let vc = invoke.presentingViewController() else {
        invoke.reject("Görünüm denetleyicisi bulunamadı")
        return
      }
      let activity = UIActivityViewController(activityItems: [URL(fileURLWithPath: args.path)], applicationActivities: nil)
      activity.setValue(args.title, forKey: "subject")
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

extension CGImagePropertyOrientation {
  init(_ o: UIImage.Orientation) {
    switch o {
    case .up: self = .up
    case .down: self = .down
    case .left: self = .left
    case .right: self = .right
    case .upMirrored: self = .upMirrored
    case .downMirrored: self = .downMirrored
    case .leftMirrored: self = .leftMirrored
    case .rightMirrored: self = .rightMirrored
    @unknown default: self = .up
    }
  }
}
