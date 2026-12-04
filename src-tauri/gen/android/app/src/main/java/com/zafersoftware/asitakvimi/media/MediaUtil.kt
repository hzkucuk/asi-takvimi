package com.zafersoftware.asitakvimi.media

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.net.Uri
import androidx.exifinterface.media.ExifInterface
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.UUID

/** Önbellek yardımcıları: fotoğraf/PDF çıktıları `cache/asi-media`, PDF `cache/asi-pdf`, giden eşitleme `cache/sync-out`, gelen eşitleme dosyaları `cache/sync-in`. */
object AsiCache {
    fun media(ctx: Context): File = File(ctx.cacheDir, "asi-media").also { it.mkdirs() }
    fun syncIn(ctx: Context): File = File(ctx.cacheDir, "sync-in").also { it.mkdirs() }
    /** Paylaşılabilen PDF çıktıları (FileProvider yalnızca bu klasörü ve `sync-out`'u açar). */
    fun pdf(ctx: Context): File = File(ctx.cacheDir, "asi-pdf").also { it.mkdirs() }
    /** Dışa verilen `.asitakvimi` eşitleme dosyaları (Rust yazar, `cache/sync-out`). */
    fun syncOut(ctx: Context): File = File(ctx.cacheDir, "sync-out").also { it.mkdirs() }

    /** Hassas veri: bir günden eski çıktılar silinir. */
    fun prune(ctx: Context) {
        val limit = System.currentTimeMillis() - 24L * 3600 * 1000
        media(ctx).listFiles()?.forEach { if (it.lastModified() < limit) it.delete() }
        pdf(ctx).listFiles()?.forEach { if (it.lastModified() < limit) it.delete() }
    }

    /** Yalnızca PDF ve eşitleme çıktısı klasörlerindeki düz dosyalar paylaşılabilir (sync-in, veritabanı vb. değil). */
    fun isShareable(ctx: Context, path: String): Boolean {
        val f = File(path)
        if (!f.isFile) return false
        val real = f.canonicalPath
        return listOf(pdf(ctx), syncOut(ctx)).any { real.startsWith(it.canonicalPath + File.separator) }
    }

    fun isInsideCache(ctx: Context, path: String): Boolean {
        val base = ctx.cacheDir.canonicalPath + File.separator
        return File(path).canonicalPath.startsWith(base)
    }
}

/** Görüntüyü çöz, EXIF yönünü uygula, iki JPEG üret (ana: 1600 px / 0.82 / <=3 MB, eşitleme: 1200 px / 0.7 / <=600 KB). */
object ImagePipeline {
    private const val MAIN_EDGE = 1600
    private const val SYNC_EDGE = 1200
    private const val MAIN_BYTES = 3 * 1024 * 1024
    private const val SYNC_BYTES = 600 * 1024

    fun process(ctx: Context, uri: Uri): JSObject {
        val src = decode(ctx, uri)
        val main = fit(src, MAIN_EDGE)
        val (mainBytes, mainBmp) = encode(main, 82, MAIN_BYTES)
        val syncSrc = if (maxOf(main.width, main.height) > SYNC_EDGE) fit(main, SYNC_EDGE) else main
        val (syncBytes, _) = encode(syncSrc, 70, SYNC_BYTES)
        val id = UUID.randomUUID().toString()
        val dir = AsiCache.media(ctx)
        val mainFile = File(dir, "foto-$id.jpg").apply { writeBytes(mainBytes) }
        val syncFile = File(dir, "foto-$id-s.jpg").apply { writeBytes(syncBytes) }
        return JSObject().apply {
            put("mainPath", mainFile.absolutePath)
            put("syncPath", syncFile.absolutePath)
            put("width", mainBmp.width)
            put("height", mainBmp.height)
        }
    }

    fun pages(list: List<JSObject>): JSObject = JSObject().apply {
        val arr = JSArray()
        list.forEach { arr.put(it) }
        put("pages", arr)
    }

    private fun decode(ctx: Context, uri: Uri): Bitmap {
        val resolver = ctx.contentResolver
        // 1) Boyut: bellek için yaklaşık 2x hedef kenara örnekle.
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        require(bounds.outWidth > 0 && bounds.outHeight > 0) { "görüntü okunamadı" }
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= MAIN_EDGE) sample *= 2
        val opts = BitmapFactory.Options().apply { inSampleSize = sample }
        val raw = resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, opts) }
            ?: error("görüntü çözülemedi")
        // 2) EXIF yönü.
        val orientation = resolver.openInputStream(uri)?.use {
            ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)
        } ?: ExifInterface.ORIENTATION_NORMAL
        val m = Matrix()
        when (orientation) {
            ExifInterface.ORIENTATION_ROTATE_90 -> m.postRotate(90f)
            ExifInterface.ORIENTATION_ROTATE_180 -> m.postRotate(180f)
            ExifInterface.ORIENTATION_ROTATE_270 -> m.postRotate(270f)
            ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> m.postScale(-1f, 1f)
            ExifInterface.ORIENTATION_FLIP_VERTICAL -> m.postScale(1f, -1f)
            ExifInterface.ORIENTATION_TRANSPOSE -> { m.postRotate(90f); m.postScale(-1f, 1f) }
            ExifInterface.ORIENTATION_TRANSVERSE -> { m.postRotate(-90f); m.postScale(-1f, 1f) }
        }
        val oriented = if (m.isIdentity) raw else Bitmap.createBitmap(raw, 0, 0, raw.width, raw.height, m, true)
        // JPEG alfa tutmaz: şeffaf kaynakları beyaza oturt.
        return flatten(oriented)
    }

    private fun flatten(b: Bitmap): Bitmap {
        if (!b.hasAlpha()) return b
        val out = Bitmap.createBitmap(b.width, b.height, Bitmap.Config.ARGB_8888)
        Canvas(out).apply { drawColor(Color.WHITE); drawBitmap(b, 0f, 0f, null) }
        return out
    }

    private fun fit(b: Bitmap, maxEdge: Int): Bitmap {
        val longest = maxOf(b.width, b.height)
        if (longest <= maxEdge) return b
        val k = maxEdge.toFloat() / longest
        return Bitmap.createScaledBitmap(b, maxOf(1, (b.width * k).toInt()), maxOf(1, (b.height * k).toInt()), true)
    }

    /** Kaliteyi adım adım düşürür; yine sınırı aşarsa boyutu küçültüp yeniden dener. */
    private fun encode(bmp: Bitmap, quality: Int, limit: Int): Pair<ByteArray, Bitmap> {
        var img = bmp
        var q = quality
        while (true) {
            val out = ByteArrayOutputStream()
            img.compress(Bitmap.CompressFormat.JPEG, q, out)
            if (out.size() <= limit || (q <= 30 && img.width < 400)) return out.toByteArray() to img
            if (q > 31) {
                q = maxOf(30, q - 8)
            } else {
                img = fit(img, (maxOf(img.width, img.height) * 0.85f).toInt())
                q = quality
            }
        }
    }
}
