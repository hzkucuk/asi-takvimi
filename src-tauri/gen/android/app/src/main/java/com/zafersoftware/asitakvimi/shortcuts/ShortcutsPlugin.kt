package com.zafersoftware.asitakvimi.shortcuts

import android.app.Activity
import android.content.Intent
import android.net.Uri
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat
import androidx.core.graphics.drawable.IconCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import com.zafersoftware.asitakvimi.R

@InvokeArg
class ChildArg {
    var id: Long = 0
    lateinit var name: String
}

@InvokeArg
class ChildrenArgs {
    lateinit var children: Array<ChildArg>
}

/**
 * Çocuk başına dinamik launcher kısayolu ("Defne — aşı kaydet").
 * Yalnızca Rust'tan çağrılır (JS'e komut/izin açılmaz). Kısayol hedefi sabit biçimli
 * `asitakvimi://kaydet?cocuk={id}` bağlantısıdır; çocuk adı URL'ye girmez, yalnızca etikettedir.
 * Bu bağlantı da veritabanına yazmaz: yalnızca AsiKaydet alt sayfasını önceden doldurarak açar.
 */
@TauriPlugin
class ShortcutsPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun setChildShortcuts(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(ChildrenArgs::class.java)
            val ctx = activity.applicationContext
            // Statik kısayollar (2) aynı sınırı paylaşır.
            val limit = minOf(4, ShortcutManagerCompat.getMaxShortcutCountPerActivity(ctx) - 2).coerceAtLeast(0)
            val list = args.children.take(limit).mapNotNull { c ->
                if (c.id <= 0L) return@mapNotNull null
                val label = c.name.trim().take(60)
                if (label.isEmpty()) return@mapNotNull null
                val intent = Intent(Intent.ACTION_VIEW, Uri.parse("asitakvimi://kaydet?cocuk=${c.id}"))
                    .setPackage(ctx.packageName)
                ShortcutInfoCompat.Builder(ctx, "kaydet_${c.id}")
                    .setShortLabel(ctx.getString(R.string.shortcut_child_record, label))
                    .setLongLabel(ctx.getString(R.string.shortcut_child_record, label))
                    .setIcon(IconCompat.createWithResource(ctx, R.mipmap.ic_launcher))
                    .setIntent(intent)
                    .build()
            }
            ShortcutManagerCompat.setDynamicShortcuts(ctx, list)
            invoke.resolve()
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }
}
