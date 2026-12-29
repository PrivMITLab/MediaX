// DownloadService — foreground service that runs one download at a time,
// posts progress notifications and survives the activity going away.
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

class DownloadService : Service() {

    private var running = false

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_CANCEL -> {
                running = false
                return START_NOT_STICKY
            }
            ACTION_START -> {
                val url = intent.getStringExtra(EXTRA_URL) ?: return START_NOT_STICKY
                val format = intent.getStringExtra(EXTRA_FORMAT)
                startForeground(NOTIFY_ID, buildNotification("Starting…", 0))
                Thread {
                    runDownload(url, format)
                    stopSelf()
                }.start()
            }
        }
        return START_NOT_STICKY
    }

    private fun runDownload(url: String, requestedFormat: String?) {
        running = true
        val dir = File(
            Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
            "MediaX"
        ).apply { mkdirs() }

        val ffmpegPath = bundledFfmpegPath()
        val chosenFormat = requestedFormat?.takeIf { it.isNotBlank() } ?: if (ffmpegPath != null) {
            "bestvideo*+bestaudio/best"
        } else {
            // Without bundled ffmpeg on Android, pick a single muxed stream so yt-dlp never fails.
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

        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        try {
            val code = PythonBridge.download(this, url, options) { line ->
                if (!running) return@download
                val progress = parseProgress(line)
                if (progress != null) {
                    nm.notify(
                        NOTIFY_ID,
                        buildNotification(
                            progress.optString("filename", "Downloading…"),
                            percentOf(progress)
                        )
                    )
                }
            }
            if (code == 0) {
                nm.notify(NOTIFY_ID, buildNotification("Download finished", 100))
            } else {
                nm.notify(NOTIFY_ID, buildNotification("Download failed (code $code)", 0))
            }
        } catch (e: Throwable) {
            nm.notify(NOTIFY_ID, buildNotification("Failed: ${e.message}", 0))
        }
    }

    private fun parseProgress(line: String): JSONObject? = try {
        if (line.trimStart().startsWith("{")) JSONObject(line) else null
    } catch (e: Throwable) {
        null
    }

    private fun percentOf(o: JSONObject): Int {
        val dl = o.optLong("downloaded_bytes", 0)
        val total = o.optLong("total_bytes", o.optLong("total_bytes_estimate", 0))
        return if (total > 0) ((dl * 100) / total).toInt() else 0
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
        const val EXTRA_URL = "url"
        const val EXTRA_FORMAT = "format"

        fun start(context: Context, url: String, format: String? = null) {
            val i = Intent(context, DownloadService::class.java)
                .setAction(ACTION_START)
                .putExtra(EXTRA_URL, url)
                .putExtra(EXTRA_FORMAT, format)
            context.startForegroundService(i)
        }

        fun cancel(context: Context) {
            context.startService(
                Intent(context, DownloadService::class.java).setAction(ACTION_CANCEL)
            )
        }
    }
}
