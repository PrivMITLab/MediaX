// DownloadStore — live state & lightweight persistence for Android downloads.
package com.privmitlab.mediax

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger

data class DownloadRecord(
    val id: Int,
    val url: String,
    val format: String,
    val formatLabel: String,
    @Volatile var title: String,
    @Volatile var state: String, // "Queued" | "Downloading" | "Completed" | "Failed" | "Cancelled"
    @Volatile var percent: Int = 0,
    @Volatile var speed: String = "",
    @Volatile var eta: String = "",
    @Volatile var outputPath: String = "",
    @Volatile var error: String = "",
    val createdAt: Long = System.currentTimeMillis(),
)

object DownloadStore {
    private const val PREFS_NAME = "mediax_android_queue"
    private const val KEY_ITEMS = "items"
    private const val MAX_ITEMS = 40

    private val nextId = AtomicInteger(1)
    private val items = CopyOnWriteArrayList<DownloadRecord>()
    private val listeners = CopyOnWriteArrayList<() -> Unit>()
    private var loaded = false

    fun load(context: Context) {
        if (loaded) return
        loaded = true
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_ITEMS, null) ?: return
        try {
            val arr = JSONArray(raw)
            var maxSeen = 0
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                val id = o.optInt("id", i + 1)
                if (id > maxSeen) maxSeen = id
                val savedState = o.optString("state", "Failed")
                // Never show stale "Downloading" after process death.
                val state = if (savedState == "Downloading" || savedState == "Queued") {
                    "Cancelled"
                } else {
                    savedState
                }
                items.add(
                    DownloadRecord(
                        id = id,
                        url = o.optString("url", ""),
                        format = o.optString("format", ""),
                        formatLabel = o.optString("formatLabel", "Video"),
                        title = o.optString("title", o.optString("url", "Download")),
                        state = state,
                        percent = o.optInt("percent", 0),
                        speed = "",
                        eta = "",
                        outputPath = o.optString("outputPath", ""),
                        error = o.optString("error", ""),
                        createdAt = o.optLong("createdAt", System.currentTimeMillis()),
                    )
                )
            }
            nextId.set(maxSeen + 1)
        } catch (_: Throwable) {
            // Ignore corrupt saved state cleanly.
        }
    }

    private fun save(context: Context) {
        try {
            val arr = JSONArray()
            for (it in items.take(MAX_ITEMS)) {
                arr.put(
                    JSONObject().apply {
                        put("id", it.id)
                        put("url", it.url)
                        put("format", it.format)
                        put("formatLabel", it.formatLabel)
                        put("title", it.title)
                        put("state", it.state)
                        put("percent", it.percent)
                        put("outputPath", it.outputPath)
                        put("error", it.error)
                        put("createdAt", it.createdAt)
                    }
                )
            }
            context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
                .edit()
                .putString(KEY_ITEMS, arr.toString())
                .apply()
        } catch (_: Throwable) {
        }
    }

    fun add(context: Context, url: String, format: String, formatLabel: String): DownloadRecord {
        load(context)
        val rec = DownloadRecord(
            id = nextId.getAndIncrement(),
            url = url,
            format = format,
            formatLabel = formatLabel,
            title = url,
            state = "Queued",
        )
        items.add(0, rec)
        while (items.size > MAX_ITEMS) {
            items.removeAt(items.lastIndex)
        }
        save(context)
        notifyListeners()
        return rec
    }

    fun find(id: Int): DownloadRecord? = items.firstOrNull { it.id == id }

    fun snapshot(): List<DownloadRecord> = items.toList()

    fun update(context: Context, id: Int, persist: Boolean = false, fn: (DownloadRecord) -> Unit) {
        val rec = find(id) ?: return
        fn(rec)
        if (persist) save(context)
        notifyListeners()
    }

    fun clearFinished(context: Context) {
        items.removeAll { it.state == "Completed" || it.state == "Failed" || it.state == "Cancelled" }
        save(context)
        notifyListeners()
    }

    fun addListener(fn: () -> Unit) {
        listeners.add(fn)
    }

    fun removeListener(fn: () -> Unit) {
        listeners.remove(fn)
    }

    private fun notifyListeners() {
        for (fn in listeners) {
            try {
                fn()
            } catch (_: Throwable) {
            }
        }
    }
}
