package com.zafersoftware.asitakvimi.calendar

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.provider.CalendarContract
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class CalendarArgs {
    lateinit var title: String
    lateinit var description: String
    /** Tüm gün etkinliği için gün başı, UTC gece yarısı (ms). */
    var beginMs: Long = 0
    /** Ertesi günün UTC gece yarısı (ms). */
    var endMs: Long = 0
}

/**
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
}
