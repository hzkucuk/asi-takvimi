package android.print

import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import java.io.File

/**
 * `PrintDocumentAdapter`'ı doğrudan dosyaya yazar (yazdırma iletişim kutusu olmadan).
 * `onLayout`/`onWrite` geri çağrı sınıfları paket-yerel olduğundan bu yardımcı `android.print` paketindedir.
 */
object PdfPrint {
    fun print(adapter: PrintDocumentAdapter, attrs: PrintAttributes, out: File, done: (Boolean) -> Unit) {
        adapter.onLayout(null, attrs, CancellationSignal(), object : PrintDocumentAdapter.LayoutResultCallback() {
            override fun onLayoutFinished(info: PrintDocumentInfo?, changed: Boolean) {
                val fd = try {
                    ParcelFileDescriptor.open(out, ParcelFileDescriptor.MODE_CREATE or ParcelFileDescriptor.MODE_TRUNCATE or ParcelFileDescriptor.MODE_READ_WRITE)
                } catch (e: Exception) {
                    done(false); return
                }
                adapter.onWrite(arrayOf(PageRange.ALL_PAGES), fd, CancellationSignal(), object : PrintDocumentAdapter.WriteResultCallback() {
                    override fun onWriteFinished(pages: Array<out PageRange>?) {
                        try { fd.close() } catch (_: Exception) {}
                        adapter.onFinish()
                        done(true)
                    }

                    override fun onWriteFailed(error: CharSequence?) {
                        try { fd.close() } catch (_: Exception) {}
                        adapter.onFinish()
                        done(false)
                    }
                })
            }

            override fun onLayoutFailed(error: CharSequence?) {
                done(false)
            }
        }, null)
    }
}
