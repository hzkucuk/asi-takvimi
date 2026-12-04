package com.zafersoftware.asitakvimi.media

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.view.View
import android.widget.RemoteViews
import com.zafersoftware.asitakvimi.R
import org.json.JSONObject
import java.time.LocalDate
import java.time.temporal.ChronoUnit
import java.util.Calendar

/** Widget verisi `SharedPreferences("asi_widget")` içinde JSON olarak durur; "kalan gün" her çizimde yeniden hesaplanır. */
object WidgetStore {
    private const val PREFS = "asi_widget"
    private const val KEY = "json"
    private const val ACTION_MIDNIGHT = "com.zafersoftware.asitakvimi.WIDGET_MIDNIGHT"

    fun save(ctx: Context, json: String) {
        ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putString(KEY, json).apply()
        refreshAll(ctx)
    }

    fun load(ctx: Context): JSONObject? = try {
        ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).getString(KEY, null)?.let { JSONObject(it) }
    } catch (e: Exception) {
        null
    }

    fun refreshAll(ctx: Context) {
        val mgr = AppWidgetManager.getInstance(ctx)
        for (cls in listOf(AsiWidgetSmall::class.java, AsiWidgetMedium::class.java)) {
            val ids = mgr.getAppWidgetIds(ComponentName(ctx, cls))
            if (ids.isNotEmpty()) {
                val medium = cls == AsiWidgetMedium::class.java
                ids.forEach { mgr.updateAppWidget(it, WidgetRender.build(ctx, medium)) }
            }
        }
        scheduleMidnight(ctx)
    }

    /** Gece yarısından hemen sonra (kesin olmayan alarm, izin gerekmez) widget'ları yeniden çizdirir. */
    fun scheduleMidnight(ctx: Context) {
        val am = ctx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val cal = Calendar.getInstance().apply {
            add(Calendar.DAY_OF_YEAR, 1)
            set(Calendar.HOUR_OF_DAY, 0); set(Calendar.MINUTE, 0); set(Calendar.SECOND, 5); set(Calendar.MILLISECOND, 0)
        }
        val pi = PendingIntent.getBroadcast(
            ctx, 0, Intent(ctx, AsiWidgetSmall::class.java).setAction(ACTION_MIDNIGHT),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        am.set(AlarmManager.RTC, cal.timeInMillis, pi)
    }

    fun isMidnightAction(i: Intent) = i.action == ACTION_MIDNIGHT
}

private data class Row(val child: String, val color: Int, val vaccine: String, val dose: String, val days: Int)

object WidgetRender {
    private val BRASS = Color.parseColor("#E8B84A")
    private val CORAL = Color.parseColor("#FF8E6E")

    private fun rows(data: JSONObject): List<Row> {
        val items = data.optJSONArray("items") ?: return emptyList()
        val today = LocalDate.now()
        // `hidden` (bildirimlerde içerik gizli): ad ve renk gösterilmez. Ön yüz ayrıca childName'i boş gönderir.
        val hidden = data.optBoolean("hidden", false)
        val out = ArrayList<Row>()
        for (i in 0 until items.length()) {
            val o = items.optJSONObject(i) ?: continue
            val due = try { LocalDate.parse(o.optString("dueDate")) } catch (e: Exception) { continue }
            val color = try { Color.parseColor(o.optString("color", "#E8B84A")) } catch (e: Exception) { BRASS }
            out += Row(if (hidden) "" else o.optString("childName"), color, o.optString("vaccineShort"), o.optString("doseLabel"),
                ChronoUnit.DAYS.between(today, due).toInt())
        }
        return out.sortedBy { it.days }
    }

    private fun dayText(d: Int, data: JSONObject): String = when {
        d < 0 -> data.optString("lateDaysText", "{n} gün gecikti").replace("{n}", (-d).toString())
        d == 0 -> data.optString("todayText", "Bugün")
        d == 1 -> data.optString("tomorrowText", "Yarın")
        else -> data.optString("inDaysText", "{n} gün").replace("{n}", d.toString())
    }

    fun build(ctx: Context, medium: Boolean): RemoteViews {
        val data = WidgetStore.load(ctx) ?: JSONObject()
        val list = rows(data)
        val rv = RemoteViews(ctx.packageName, if (medium) R.layout.widget_medium else R.layout.widget_small)
        val open = PendingIntent.getActivity(
            ctx, 1, Intent(Intent.ACTION_VIEW, Uri.parse("asitakvimi://bugun")).setPackage(ctx.packageName),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        rv.setOnClickPendingIntent(R.id.widget_root, open)
        val empty = data.optString("emptyText", "Yaklaşan aşı yok")
        if (list.isEmpty()) {
            rv.setViewVisibility(R.id.widget_content, View.GONE)
            rv.setViewVisibility(R.id.widget_empty, View.VISIBLE)
            rv.setTextViewText(R.id.widget_empty, empty)
            return rv
        }
        rv.setViewVisibility(R.id.widget_content, View.VISIBLE)
        rv.setViewVisibility(R.id.widget_empty, View.GONE)
        if (!medium) {
            val r = list.first()
            val late = r.days < 0
            // Ad boşsa (gizli) ad ve renk noktası hiç gösterilmez.
            val named = r.child.isNotBlank()
            rv.setViewVisibility(R.id.s_child, if (named) View.VISIBLE else View.GONE)
            rv.setViewVisibility(R.id.s_dot, if (named) View.VISIBLE else View.GONE)
            rv.setTextViewText(R.id.s_child, r.child)
            rv.setInt(R.id.s_dot, "setColorFilter", r.color)
            rv.setTextViewText(R.id.s_state, (if (late) data.optString("lateText", "Gecikti") else data.optString("nextText", "Sıradaki")).uppercase())
            rv.setTextColor(R.id.s_state, if (late) CORAL else BRASS)
            rv.setTextViewText(R.id.s_vaccine, r.vaccine)
            rv.setTextViewText(R.id.s_dose, r.dose)
            rv.setTextViewText(R.id.s_days, dayText(r.days, data))
            rv.setInt(R.id.s_days, "setBackgroundResource", if (late) R.drawable.widget_chip_coral else R.drawable.widget_chip_brass)
        } else {
            rv.setTextViewText(R.id.m_title, data.optString("title", "Aşı Takvimi").uppercase())
            val ids = listOf(
                intArrayOf(R.id.m_row1, R.id.m_dot1, R.id.m_vac1, R.id.m_sub1, R.id.m_days1),
                intArrayOf(R.id.m_row2, R.id.m_dot2, R.id.m_vac2, R.id.m_sub2, R.id.m_days2),
                intArrayOf(R.id.m_row3, R.id.m_dot3, R.id.m_vac3, R.id.m_sub3, R.id.m_days3)
            )
            ids.forEachIndexed { i, id ->
                val r = list.getOrNull(i)
                if (r == null) {
                    rv.setViewVisibility(id[0], View.GONE)
                } else {
                    rv.setViewVisibility(id[0], View.VISIBLE)
                    val named = r.child.isNotBlank()
                    rv.setViewVisibility(id[1], if (named) View.VISIBLE else View.GONE)
                    rv.setInt(id[1], "setColorFilter", r.color)
                    rv.setTextViewText(id[2], r.vaccine)
                    rv.setTextViewText(id[3], if (named) "${r.child} · ${r.dose}" else r.dose)
                    rv.setTextViewText(id[4], dayText(r.days, data))
                    rv.setInt(id[4], "setBackgroundResource", if (r.days < 0) R.drawable.widget_chip_coral else R.drawable.widget_chip_brass)
                }
            }
        }
        return rv
    }
}

open class BaseAsiWidget(private val medium: Boolean) : AppWidgetProvider() {
    override fun onUpdate(ctx: Context, mgr: AppWidgetManager, ids: IntArray) {
        ids.forEach { mgr.updateAppWidget(it, WidgetRender.build(ctx, medium)) }
        WidgetStore.scheduleMidnight(ctx)
    }

    override fun onEnabled(ctx: Context) = WidgetStore.scheduleMidnight(ctx)

    override fun onReceive(ctx: Context, intent: Intent) {
        super.onReceive(ctx, intent)
        // Gece yarısı alarmı: iki boyutu da yeniden çiz (alarm küçük sağlayıcıya yönlenir).
        if (WidgetStore.isMidnightAction(intent) ||
            intent.action == Intent.ACTION_DATE_CHANGED || intent.action == Intent.ACTION_TIMEZONE_CHANGED
        ) WidgetStore.refreshAll(ctx)
    }
}

class AsiWidgetSmall : BaseAsiWidget(false)
class AsiWidgetMedium : BaseAsiWidget(true)
