package com.zafersoftware.asitakvimi.calendar

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.provider.CalendarContract
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import androidx.activity.result.IntentSenderRequest
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.mlkit.vision.documentscanner.GmsDocumentScannerOptions
import com.google.mlkit.vision.documentscanner.GmsDocumentScanning
import com.google.mlkit.vision.documentscanner.GmsDocumentScanningResult
import com.google.android.gms.tasks.Tasks
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import app.tauri.plugin.JSArray
import com.zafersoftware.asitakvimi.media.AsiCache
import com.zafersoftware.asitakvimi.media.HtmlPdf
import com.zafersoftware.asitakvimi.media.ImagePipeline
import com.zafersoftware.asitakvimi.media.SyncFiles
import com.zafersoftware.asitakvimi.media.WidgetStore
import org.json.JSONObject
import java.io.File

@InvokeArg
class CalendarArgs {
    lateinit var title: String
    lateinit var description: String
    /** Tüm gün etkinliği için gün başı, UTC gece yarısı (ms). */
    var beginMs: Long = 0
    /** Ertesi günün UTC gece yarısı (ms). */
    var endMs: Long = 0
}

@InvokeArg
class OcrArgs {
    lateinit var path: String
    /** Okumadan sonra silinecek kardeş dosya (sayfanın eşitleme kopyası). */
    var remove: String? = null
}

@InvokeArg
class HtmlPdfArgs {
    lateinit var html: String
    lateinit var fileName: String
}

@InvokeArg
class ShareFileArgs {
    lateinit var path: String
    var mime: String = "application/octet-stream"
    var title: String = ""
}

@InvokeArg
class WidgetArgs {
    lateinit var json: String
}

/**
 * Not: bu sınıf, "takvime ekle"nin yanında belge tarama, fotoğraf seçme, HTML->PDF, dosya paylaşma,
 * `.asitakvimi` eşitleme dosyası ve widget verisi komutlarını da taşır (tek yerel eklenti; bkz. plugins/native/src/lib.rs).
 *
 * "Takvime ekle": `ACTION_INSERT` ile kullanıcının takvim uygulamasında hazır doldurulmuş etkinlik
 * ekranı açılır; kaydı kullanıcı onaylar. HİÇBİR takvim izni (READ/WRITE_CALENDAR) gerekmez/istenmez.
 * Yalnızca Rust'tan çağrılır (JS'e komut/izin açılmaz); başlık/tarih/açıklama Rust'ta veritabanından kurulur.
 */
@TauriPlugin
class CalendarPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun addToCalendar(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(CalendarArgs::class.java)
            val intent = Intent(Intent.ACTION_INSERT).apply {
                data = CalendarContract.Events.CONTENT_URI
                putExtra(CalendarContract.EXTRA_EVENT_BEGIN_TIME, args.beginMs)
                putExtra(CalendarContract.EXTRA_EVENT_END_TIME, args.endMs)
                putExtra(CalendarContract.EXTRA_EVENT_ALL_DAY, true)
                putExtra(CalendarContract.Events.TITLE, args.title)
                putExtra(CalendarContract.Events.DESCRIPTION, args.description)
            }
            activity.runOnUiThread {
                try {
                    activity.startActivity(intent)
                    invoke.resolve()
                } catch (ex: ActivityNotFoundException) {
                    invoke.reject("Takvim uygulaması bulunamadı", "no_calendar")
                } catch (ex: Exception) {
                    invoke.reject(ex.message)
                }
            }
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    // ---------- Eşitleme dosyası (.asitakvimi) ----------

    private var web: WebView? = null
    @Volatile private var pendingSync: String? = null
    @Volatile private var importing: Thread? = null

    override fun load(webView: WebView) {
        web = webView
        // Soğuk açılış: başlatan intent bir eşitleme dosyası olabilir. Yeniden işlenmesin diye intent sıfırlanır.
        // Kopya SENKRON yapılır: `takePendingSyncFile` çağrıldığında sonuç kesinlikle hazırdır.
        val intent = activity.intent
        if (intent != null && (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0) {
            val path = SyncFiles.import(activity.applicationContext, intent)
            if (path != null) {
                pendingSync = path
                // Tüketildi: etkinlik yeniden oluşturulunca (döndürme, süreç yenileme) dosya yeniden sunulmasın.
                consumeIntent()
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        handleIntent(intent)
    }

    private fun consumeIntent() {
        activity.runOnUiThread { activity.intent = Intent(Intent.ACTION_MAIN) }
    }

    private fun handleIntent(intent: Intent) {
        val t = Thread {
            val path = SyncFiles.import(activity.applicationContext, intent) ?: return@Thread
            pendingSync = path
            consumeIntent()
            dispatchSyncEvent(path)
        }
        importing = t
        t.start()
    }

    private fun dispatchSyncEvent(path: String) {
        val w = web ?: return
        val detail = JSONObject().put("path", path).toString()
        w.post { w.evaluateJavascript("window.dispatchEvent(new CustomEvent('sync-file-opened',{detail:$detail}))", null) }
    }

    @Command
    fun takePendingSyncFile(invoke: Invoke) {
        // Sürmekte olan kopya varsa bitmesini bekle (en çok 15 sn): dosya kaçmasın.
        try { importing?.join(15_000) } catch (_: InterruptedException) {}
        val ret = JSObject()
        ret.put("path", pendingSync)
        pendingSync = null
        invoke.resolve(ret)
    }

    // ---------- Belge tarama / fotoğraf seçme ----------

    @Command
    fun scanDocument(invoke: Invoke) {
        try {
            val options = GmsDocumentScannerOptions.Builder()
                .setGalleryImportAllowed(true)
                .setPageLimit(10)
                .setResultFormats(GmsDocumentScannerOptions.RESULT_FORMAT_JPEG)
                .setScannerMode(GmsDocumentScannerOptions.SCANNER_MODE_FULL)
                .build()
            GmsDocumentScanning.getClient(options).getStartScanIntent(activity)
                .addOnSuccessListener { sender ->
                    try {
                        startIntentSenderForResult(invoke, IntentSenderRequest.Builder(sender).build(), "scanResult")
                    } catch (ex: Exception) {
                        invoke.reject(ex.message, "scanner_unavailable")
                    }
                }
                .addOnFailureListener { invoke.reject("Belge tarayıcı kullanılamıyor", "scanner_unavailable") }
        } catch (ex: Exception) {
            invoke.reject(ex.message, "scanner_unavailable")
        }
    }

    @ActivityCallback
    fun scanResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode != Activity.RESULT_OK) {
            invoke.resolve(ImagePipeline.pages(emptyList()))
            return
        }
        val scan = GmsDocumentScanningResult.fromActivityResultIntent(result.data)
        val uris: List<Uri> = scan?.pages?.map { it.imageUri } ?: emptyList()
        Thread {
            try {
                val ctx = activity.applicationContext
                AsiCache.prune(ctx)
                invoke.resolve(ImagePipeline.pages(uris.map { ImagePipeline.process(ctx, it) }))
            } catch (ex: Exception) {
                invoke.reject("Fotoğraf kaydedilemedi")
            }
        }.start()
    }

    @Command
    fun pickImage(invoke: Invoke) {
        try {
            val req = PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)
            val intent = ActivityResultContracts.PickVisualMedia().createIntent(activity, req)
            startActivityForResult(invoke, intent, "pickResult")
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    @ActivityCallback
    fun pickResult(invoke: Invoke, result: ActivityResult) {
        val uri: Uri? = if (result.resultCode == Activity.RESULT_OK) {
            ActivityResultContracts.PickVisualMedia().parseResult(result.resultCode, result.data)
        } else null
        if (uri == null) {
            invoke.resolve(ImagePipeline.pages(emptyList()))
            return
        }
        Thread {
            try {
                val ctx = activity.applicationContext
                AsiCache.prune(ctx)
                invoke.resolve(ImagePipeline.pages(listOf(ImagePipeline.process(ctx, uri))))
            } catch (ex: Exception) {
                invoke.reject("Fotoğraf okunamadı")
            }
        }.start()
    }

    // ---------- PDF ----------

    @Command
    fun htmlToPdf(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(HtmlPdfArgs::class.java)
            activity.runOnUiThread {
                try {
                    HtmlPdf.render(activity, args.html, args.fileName) { file, err ->
                        if (file != null) invoke.resolve(JSObject().put("path", file.absolutePath))
                        else invoke.reject(err ?: "PDF hazırlanamadı")
                    }
                } catch (ex: Exception) {
                    invoke.reject(ex.message)
                }
            }
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    // ---------- Dosya paylaşma ----------

    @Command
    fun shareFile(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(ShareFileArgs::class.java)
            val ctx = activity.applicationContext
            val file = File(args.path)
            if (!file.isFile || !AsiCache.isShareable(ctx, args.path)) {
                invoke.reject("Dosya paylaşılamaz")
                return
            }
            val uri = FileProvider.getUriForFile(ctx, "${ctx.packageName}.fileprovider", file)
            val send = Intent(Intent.ACTION_SEND).apply {
                type = args.mime
                putExtra(Intent.EXTRA_STREAM, uri)
                if (args.title.isNotEmpty()) putExtra(Intent.EXTRA_SUBJECT, args.title)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                clipData = android.content.ClipData.newRawUri(file.name, uri)
            }
            val chooser = Intent.createChooser(send, args.title.ifEmpty { null }).apply {
                // Uygulama .asitakvimi dosyalarını SEND ile de kabul ediyor; kendi listede çıkmasın
                // (seçilince dosya bu telefona geri döner, başka uygulama yoksa da doğrudan açılıyordu).
                putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(android.content.ComponentName(ctx.packageName, activity.javaClass.name)))
            }
            activity.runOnUiThread {
                try {
                    activity.startActivity(chooser)
                    invoke.resolve()
                } catch (ex: Exception) {
                    invoke.reject(ex.message)
                }
            }
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    // ---------- Widget ----------

    @Command
    fun widgetUpdate(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(WidgetArgs::class.java)
            WidgetStore.save(activity.applicationContext, args.json)
            invoke.resolve()
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    // ---------- Kâğıt aşı kartı okuma ----------

    /**
     * Uygulamanın kendi önbelleğindeki (tarayıcı/seçici çıktısı) bir JPEG'deki yazıyı telefonda okur.
     * Model uygulamayla gelir (ML Kit gömülü), internet kullanılmaz. Satırlar 0..1 aralığında konumla döner.
     */
    @Command
    fun recognizeText(invoke: Invoke) {
        val args = try { invoke.parseArgs(OcrArgs::class.java) } catch (ex: Exception) { invoke.reject("Geçersiz istek"); return }
        val ctx = activity.applicationContext
        val f = File(args.path)
        val dir = AsiCache.media(ctx).canonicalPath + File.separator
        if (!f.isFile || !f.canonicalPath.startsWith(dir)) {
            invoke.reject("Dosya bulunamadı")
            return
        }
        Thread {
            val rec = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS)
            try {
                val img = InputImage.fromFilePath(ctx, Uri.fromFile(f))
                val w = img.width.toDouble().coerceAtLeast(1.0)
                val h = img.height.toDouble().coerceAtLeast(1.0)
                val text = Tasks.await(rec.process(img))
                val lines = JSArray()
                for (b in text.textBlocks) for (l in b.lines) {
                    val r = l.boundingBox ?: continue
                    val o = JSObject()
                    o.put("text", l.text)
                    o.put("x", r.left / w)
                    o.put("y", r.top / h)
                    o.put("w", r.width() / w)
                    o.put("h", r.height() / h)
                    lines.put(o)
                }
                val out = JSObject()
                out.put("lines", lines)
                invoke.resolve(out)
            } catch (ex: Exception) {
                invoke.reject("Yazı okunamadı")
            } finally {
                rec.close()
                // Kart fotoğrafı yalnız okumak içindir: hemen silinir.
                f.delete()
                args.remove?.let { File(it) }?.takeIf { it.canonicalPath.startsWith(dir) }?.delete()
            }
        }.start()
    }
}
