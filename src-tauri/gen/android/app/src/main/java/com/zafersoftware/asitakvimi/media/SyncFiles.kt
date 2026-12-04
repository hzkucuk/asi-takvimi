package com.zafersoftware.asitakvimi.media

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import java.io.File

/**
 * Gelen `.asitakvimi` eşitleme dosyası (ACTION_VIEW / ACTION_SEND, yalnızca content://) önbelleğe kopyalanır.
 * Dosya adı ya da MIME eşleşmeyen paylaşımlar yok sayılır (octet-stream için süzgeç budur).
 */
object SyncFiles {
    const val MIME = "application/vnd.zafersoftware.asitakvimi"
    private const val EXT = ".asitakvimi"
    private const val MAX_BYTES = 50L * 1024 * 1024

    /** Intent bir eşitleme dosyası taşıyorsa önbellek yolunu döner. */
    fun import(ctx: Context, intent: Intent?): String? {
        intent ?: return null
        val uri: Uri? = when (intent.action) {
            Intent.ACTION_VIEW -> intent.data
            Intent.ACTION_SEND -> @Suppress("DEPRECATION") intent.getParcelableExtra(Intent.EXTRA_STREAM)
            else -> null
        }
        uri ?: return null
        // file:// KABUL EDİLMEZ: başka bir uygulama kendi veritabanımızı (aile anahtarıyla) kopyalattırabilirdi.
        if (uri.scheme != "content") return null
        val name = displayName(ctx, uri)
        val type = intent.type ?: ctx.contentResolver.getType(uri)
        val nameOk = name?.endsWith(EXT, ignoreCase = true) == true
        // Ad ya da MIME tutmuyorsa (WhatsApp adı/türü kaybedebilir) dosyanın ilk 8 baytına bak: "ASISYNC1".
        if (!nameOk && type != MIME && !hasMagic(ctx, uri)) return null
        return try {
            val dir = AsiCache.syncIn(ctx)
            dir.listFiles()?.forEach { it.delete() }
            val dest = File(dir, "gelen-${System.currentTimeMillis()}$EXT")
            var total = 0L
            ctx.contentResolver.openInputStream(uri)?.use { input ->
                dest.outputStream().use { out ->
                    val buf = ByteArray(64 * 1024)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        total += n
                        if (total > MAX_BYTES) { dest.delete(); return null }
                        out.write(buf, 0, n)
                    }
                }
            } ?: return null
            dest.absolutePath
        } catch (e: Exception) {
            null
        }
    }

    private val MAGIC = "ASISYNC1".toByteArray(Charsets.US_ASCII)

    /** Eşitleme dosyası imzası: ilk 8 bayt "ASISYNC1". */
    private fun hasMagic(ctx: Context, uri: Uri): Boolean = try {
        ctx.contentResolver.openInputStream(uri)?.use { input ->
            val head = ByteArray(MAGIC.size)
            var off = 0
            while (off < head.size) {
                val n = input.read(head, off, head.size - off)
                if (n < 0) break
                off += n
            }
            off == head.size && head.contentEquals(MAGIC)
        } ?: false
    } catch (e: Exception) {
        false
    }

    private fun displayName(ctx: Context, uri: Uri): String? {
        return try {
            ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            } ?: uri.lastPathSegment
        } catch (e: Exception) {
            uri.lastPathSegment
        }
    }
}
