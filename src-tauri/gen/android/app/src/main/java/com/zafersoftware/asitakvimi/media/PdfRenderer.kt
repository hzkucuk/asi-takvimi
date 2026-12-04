package com.zafersoftware.asitakvimi.media

import android.app.Activity
import android.content.Context
import android.os.Handler
import android.os.Looper
import android.print.PageRange
import android.print.PdfPrint
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.webkit.WebView
import android.webkit.WebViewClient
import java.io.File

/**
 * Kendi içinde tam HTML'i görünmez bir WebView'da A4 PDF'e çevirir (çok sayfalı; Arapça şekillendirme Chromium'dadır).
 * Çıktı `cache/asi-pdf` altına yazılır. Betik çalıştırma kapalıdır; ağ erişimi uygulamada zaten yoktur.
 */
object HtmlPdf {
    fun render(activity: Activity, html: String, fileName: String, done: (File?, String?) -> Unit) {
        val ctx: Context = activity.applicationContext
        AsiCache.prune(ctx)
        val target = File(AsiCache.pdf(ctx), File(fileName).name.ifEmpty { "asi-karti.pdf" })
        val handler = Handler(Looper.getMainLooper())
        val web = WebView(activity)
        var finished = false
        fun end(f: File?, err: String?) {
            if (finished) return
            finished = true
            handler.removeCallbacksAndMessages(null)
            web.destroy()
            done(f, err)
        }
        web.settings.javaScriptEnabled = false
        web.settings.allowFileAccess = false
        web.settings.allowContentAccess = false
        web.settings.blockNetworkLoads = true
        web.webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView, url: String?) {
                // Yazı tipleri otursun, sonra yazdır.
                handler.postDelayed({
                    val attrs = PrintAttributes.Builder()
                        .setMediaSize(PrintAttributes.MediaSize.ISO_A4)
                        .setResolution(PrintAttributes.Resolution("pdf", "pdf", 300, 300))
                        .setMinMargins(PrintAttributes.Margins(0, 0, 0, 0))
                        .build()
                    val adapter: PrintDocumentAdapter = view.createPrintDocumentAdapter("asi-karti")
                    PdfPrint.print(adapter, attrs, target) { ok -> end(if (ok) target else null, if (ok) null else "PDF yazılamadı") }
                }, 400)
            }
        }
        // WebView ekrana bağlı olmadan da yazdırabilir; ölçüler A4 piksel karşılığına oturtulur.
        web.layout(0, 0, 794, 1123)
        web.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null)
        handler.postDelayed({ end(null, "PDF zaman aşımı") }, 25000)
    }
}
