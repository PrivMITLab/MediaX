// DownloadService — foreground service running downloads and updating
// DownloadStore + system notifications with real yt-dlp JSON progress.
package com.privmitlab.mediax

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Environment
import android.os.IBinder
import androidx.core.app.NotificationCompat
import org.json.JSONObject
import java.io.File
import java.util.concurrent.ConcurrentHashMap

class DownloadService : Service() {

    private val cancelledIds = ConcurrentHashMap.newKeySet<Int>()

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        DownloadStore.load(this)
        when (intent?.action) {
            ACTION_CANCEL -> {
                val id = intent.getIntExtra(EXTRA_ID, -1)
                if (id > 0) {
                    cancelledIds.add(id)
                    DownloadStore.update(this, id, persist = true) {
                        it.state = "Cancelled"
                        it.speed = ""
                        it.eta = ""
                    }
                }
                return START_NOT_STICKY
            }
            ACTION_START -> {
                val url = intent.getStringExtra(EXTRA_URL) ?: return START_NOT_STICKY
                val format = intent.getStringExtra(EXTRA_FORMAT) ?: ""
                val formatLabel = intent.getStringExtra(EXTRA_FORMAT_LABEL) ?: "Best available"
                val id = intent.getIntExtra(EXTRA_ID, -1)
                val rec = DownloadStore.find(id) ?: DownloadStore.add(this, url, format, formatLabel)
                startForeground(NOTIFY_ID, buildNotification("Starting…", 0))
                Thread {
                    runDownload(rec.id, rec.url, rec.format)
                    stopSelf()
                }.start()
            }
        }
        return START_NOT_STICKY
    }

    private fun runDownload(id: Int, url: String, requestedFormat: String) {
        val dir = File(
            Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
            "MediaX"
        ).apply { mkdirs() }

        val ffmpegPath = bundledFfmpegPath()
        val chosenFormat = requestedFormat.takeIf { it.isNotBlank() } ?: if (ffmpegPath != null) {
            "bestvideo*+bestaudio/best"
        } else {
            "best[ext=mp4]/best"
        }

        val options = mutableMapOf<String, Any?>(
            "outtmpl" to File(dir, "%(title)s [%(id)s].%(ext)s").absolutePath,
            "format" to chosenFormat,
            "progress" to true,
            "newline" to true,
            "noprogress" to false,
            "progress_template" to mapOf("download" to "%(progress)j"),
        )
        if (ffmpegPath != null) {
            options["ffmpeg_location"] = ffmpegPath
        }

        DownloadStore.update(this, id, persist = false) {
            it.state = "Downloading"
            it.percent = 0
            it.error = ""
        }

        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        var lastError = ""
        var lastFilename = ""

        try {
            val code = PythonBridge.download(this, url, options) { line ->
                if (cancelledIds.contains(id)) return@download
                val trimmed = line.trim()
                if (trimmed.startsWith("ERROR:")) {
                    lastError = trimmed.removePrefix("ERROR:").trim().take(200)
                }
                val progress = parseProgress(trimmed)
                if (progress != null) {
                    val pct = percentOf(progress)
                    val file = progress.optString("filename", "")
                    if (file.isNotBlank()) {
                        lastFilename = file
                    }
                    val title = if (file.isNotBlank()) File(file).name else url
                    val speedStr = formatSpeed(progress.optDouble("speed", Double.NaN))
                    val etaStr = formatEta(progress.optDouble("eta", Double.NaN))
                    DownloadStore.update(this, id, persist = false) {
                        it.state = "Downloading"
                        it.title = title
                        it.percent = pct
                        it.speed = speedStr
                        it.eta = etaStr
                        if (file.isNotBlank()) it.outputPath = file
                    }
                    nm.notify(NOTIFY_ID, buildNotification(title, pct))
                }
            }

            if (cancelledIds.remove(id)) {
                nm.notify(NOTIFY_ID, buildNotification("Download cancelled", 0))
                return
            }

            if (code == 0) {
                DownloadStore.update(this, id, persist = true) {
                    it.state = "Completed"
                    it.percent = 100
                    it.speed = ""
                    it.eta = ""
                    if (lastFilename.isNotBlank()) {
                        it.outputPath = lastFilename
                        it.title = File(lastFilename).name
                    }
                }
                nm.notify(NOTIFY_ID, buildNotification("Download finished", 100))
            } else {
                val msg = if (lastError.isNotBlank()) lastError else "yt-dlp exited with code $code"
                DownloadStore.update(this, id, persist = true) {
                    it.state = "Failed"
                    it.speed = ""
                    it.eta = ""
                    it.error = msg
                }
                nm.notify(NOTIFY_ID, buildNotification("Failed: $msg", 0))
            }
        } catch (e: Throwable) {
            val msg = e.message?.take(200) ?: e.javaClass.simpleName
            DownloadStore.update(this, id, persist = true) {
                it.state = "Failed"
                it.speed = ""
                it.eta = ""
                it.error = msg
            }
            nm.notify(NOTIFY_ID, buildNotification("Failed: $msg", 0))
        }
    }

    private fun parseProgress(line: String): JSONObject? = try {
        if (line.startsWith("{")) JSONObject(line) else null
    } catch (_: Throwable) {
        null
    }

    private fun percentOf(o: JSONObject): Int {
        val dl = o.optLong("downloaded_bytes", 0)
        val total = o.optLong("total_bytes", o.optLong("total_bytes_estimate", 0))
        return if (total > 0) ((dl * 100) / total).toInt().coerceIn(0, 100) else 0
    }

    private fun formatSpeed(bps: Double): String {
        if (bps.isNaN() || bps <= 0.0) return ""
        return when {
            bps >= 1024.0 * 1024.0 -> String.format("%.1f MB/s", bps / (1024.0 * 1024.0))
            bps >= 1024.0 -> String.format("%.0f KB/s", bps / 1024.0)
            else -> String.format("%.0f B/s", bps)
        }
    }

    private fun formatEta(secs: Double): String {
        if (secs.isNaN() || secs < 0.0) return ""
        val s = secs.toInt()
        val m = s / 60
        val rem = s % 60
        return if (m > 0) String.format("ETA %d:%02d", m, rem) else String.format("ETA %ds", rem)
    }

    /** Path of the per-ABI static ffmpeg binary bundled in jniLibs, or null if absent. */
    private fun bundledFfmpegPath(): String? {
        val abi = Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64-v8a"
        val libDir = applicationInfo.nativeLibraryDir ?: return null
        val plain = File(libDir, "libffmpeg.so")
        if (plain.exists()) return plain.absolutePath
        val byAbi = File(libDir, "libffmpeg-$abi.so")
        return if (byAbi.exists()) byAbi.absolutePath else null
    }

    private fun buildNotification(text: String, percent: Int): Notification {
        val builder = NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("MediaX")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setOnlyAlertOnce(true)
            .setOngoing(percent in 1..99)
        if (percent in 1..99) {
            builder.setProgress(100, percent, false)
        }
        return builder.build()
    }

    override fun onCreate() {
        super.onCreate()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val ch = NotificationChannel(CHANNEL_ID, "Downloads", NotificationManager.IMPORTANCE_LOW)
            (getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager)
                .createNotificationChannel(ch)
        }
    }

    companion object {
        const val CHANNEL_ID = "downloads"
        const val NOTIFY_ID = 42
        const val ACTION_START = "com.privmitlab.mediax.START"
        const val ACTION_CANCEL = "com.privmitlab.mediax.CANCEL"
        const val EXTRA_ID = "id"
        const val EXTRA_URL = "url"
        const val EXTRA_FORMAT = "format"
        const val EXTRA_FORMAT_LABEL = "format_label"

        fun enqueue(context: Context, url: String, format: String, formatLabel: String): DownloadRecord {
            val rec = DownloadStore.add(context, url, format, formatLabel)
            val i = Intent(context, DownloadService::class.java)
                .setAction(ACTION_START)
                .putExtra(EXTRA_ID, rec.id)
                .putExtra(EXTRA_URL, url)
                .putExtra(EXTRA_FORMAT, format)
                .putExtra(EXTRA_FORMAT_LABEL, formatLabel)
            context.startForegroundService(i)
            return rec
        }

        fun cancel(context: Context, id: Int) {
            context.startService(
                Intent(context, DownloadService::class.java)
                    .setAction(ACTION_CANCEL)
                    .putExtra(EXTRA_ID, id)
            )
        }
    }
}
