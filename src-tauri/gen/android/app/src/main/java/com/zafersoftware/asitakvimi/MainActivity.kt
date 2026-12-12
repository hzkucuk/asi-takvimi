package com.zafersoftware.asitakvimi

import android.os.Bundle
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  /** Alttaki gezinme çubuğu ya da açık klavye yüksekliği, CSS pikseli. */
  @Volatile private var insetBottom = 0f

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // Hedef SDK 35+ ile kenardan kenara zorunlu. Eski WebView'lar env(safe-area-inset-bottom) değerini 0
  // verdiği için alt sekme çubuğu 3 düğmeli gezinme çubuğunun altında kalıyordu. Düzen değiştirilmez
  // (WebView tam pencereyi kaplamazsa üst çentik boşluğu da kaybolur); yükseklik sayfaya
  // --android-inset-bottom olarak yazılır, CSS env() ile büyüğünü alır.
  private var imeVisible = false

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(object {
      @JavascriptInterface fun bottom(): Float = insetBottom
    }, "AsiInsets")
    // Dinleyici WebView'a değil kapsayıcıya bağlanır: WebView'ın kendi boşluk işleyişi (üst çentik
    // boşluğu) bozulmasın. Boşluklar değiştirilmeden aşağı iletilir.
    val parent = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(parent) { _, insets ->
      val b = insets.getInsets(WindowInsetsCompat.Type.navigationBars() or WindowInsetsCompat.Type.ime()).bottom
      val css = b / webView.resources.displayMetrics.density
      if (css != insetBottom) {
        insetBottom = css
        webView.evaluateJavascript(
          "document.documentElement.style.setProperty('--android-inset-bottom','${css}px')", null)
      }
      // Klavye açıkken alt menü gizlenir (BottomNav): WebView küçülmediği için sayfa bunu kendisi göremez.
      val ime = insets.isVisible(WindowInsetsCompat.Type.ime())
      if (ime != imeVisible) {
        imeVisible = ime
        webView.evaluateJavascript("document.documentElement.dataset.ime='${if (ime) 1 else 0}'", null)
      }
      insets
    }
    ViewCompat.requestApplyInsets(parent)
  }
}
