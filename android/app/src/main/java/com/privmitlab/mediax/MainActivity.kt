// MainActivity — modern dark Android UI with live Download Queue, real
// progress bars, speed/ETA, Retry/Cancel/Open actions, and Diagnostics.
package com.privmitlab.mediax

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import java.io.File

class MainActivity : AppCompatActivity() {

    private val bgColor = Color.parseColor("#0B0F1A")
    private val cardColor = Color.parseColor("#141B2D")
    private val surfaceColor = Color.parseColor("#0F1526")
    private val borderColor = Color.parseColor("#25304F")
    private val textColor = Color.parseColor("#EEF2FF")
    private val mutedColor = Color.parseColor("#94A3B8")
    private val accentColor = Color.parseColor("#7C3AED")
    private val okColor = Color.parseColor("#22C55E")
    private val warnColor = Color.parseColor("#F59E0B")
    private val errColor = Color.parseColor("#EF4444")

    private lateinit var queueContainer: LinearLayout
    private lateinit var queueCountLabel: TextView
    private var engineHealth: EngineHealth = EngineHealth(false, null, "Checking…")

    private val queueListener: () -> Unit = {
        runOnUiThread { renderQueue() }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        System.setProperty("mediax.data_dir", filesDir.absolutePath)
        System.setProperty("mediax.download_dir", downloadDir().absolutePath)

        DownloadStore.load(this)
        engineHealth = PythonBridge.checkHealth(this)

        if (intent?.action == Intent.ACTION_SEND) {
            val sharedUrl = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim()
            if (!sharedUrl.isNullOrEmpty() && sharedUrl.startsWith("http")) {
                if (engineHealth.ok) {
                    DownloadService.enqueue(this, sharedUrl, "best[ext=mp4]/best", "Best MP4")
                    Toast.makeText(this, "Added to Download Queue", Toast.LENGTH_SHORT).show()
                } else {
                    Toast.makeText(this, engineHealth.detail, Toast.LENGTH_LONG).show()
                }
            }
        }

        setContentView(buildUi())
        DownloadStore.addListener(queueListener)
        renderQueue()
    }

    override fun onResume() {
        super.onResume()
        renderQueue()
    }

    override fun onDestroy() {
        DownloadStore.removeListener(queueListener)
        super.onDestroy()
    }

    private fun dp(value: Int): Int = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        value.toFloat(),
        resources.displayMetrics
    ).toInt()

    private fun cardDrawable(fill: Int = cardColor, radius: Int = 14): GradientDrawable =
        GradientDrawable().apply {
            setColor(fill)
            cornerRadius = dp(radius).toFloat()
            setStroke(dp(1), borderColor)
        }

    private fun pillButton(label: String, fill: Int, txtColor: Int = Color.WHITE): Button =
        Button(this).apply {
            text = label
            isAllCaps = false
            textSize = 13f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(txtColor)
            setPadding(dp(12), dp(8), dp(12), dp(8))
            minHeight = dp(38)
            minimumHeight = dp(38)
            background = GradientDrawable().apply {
                setColor(fill)
                cornerRadius = dp(10).toFloat()
            }
        }

    private fun buildUi(): ScrollView {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bgColor)
            setPadding(dp(16), dp(20), dp(16), dp(28))
        }

        // Header + status badge
        val headerRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val titleCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        titleCol.addView(
            TextView(this).apply {
                text = "MediaX"
                textSize = 24f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(textColor)
            }
        )
        titleCol.addView(
            TextView(this).apply {
                text = "Download. Convert. Manage."
                textSize = 12f
                setTextColor(mutedColor)
            }
        )
        val enginePill = TextView(this).apply {
            text = if (engineHealth.ok) "● yt-dlp ${engineHealth.ytDlpVersion}" else "● Engine Error"
            textSize = 11f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(if (engineHealth.ok) okColor else errColor)
            setPadding(dp(10), dp(5), dp(10), dp(5))
            background = GradientDrawable().apply {
                setColor(if (engineHealth.ok) Color.parseColor("#132A20") else Color.parseColor("#2E1419"))
                cornerRadius = dp(999).toFloat()
                setStroke(dp(1), if (engineHealth.ok) okColor else errColor)
            }
        }
        headerRow.addView(titleCol, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        headerRow.addView(enginePill)
        root.addView(headerRow, lpMarginBottom(14))

        // New Download Card
        val dlCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(14), dp(14), dp(14))
        }
        dlCard.addView(
            TextView(this).apply {
                text = "New Download"
                textSize = 15f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(textColor)
            },
            lpMarginBottom(8)
        )
        val urlInput = EditText(this).apply {
            hint = "Paste video or audio URL (https://...)"
            setHintTextColor(mutedColor)
            setTextColor(textColor)
            textSize = 13f
            isSingleLine = true
            setPadding(dp(12), dp(10), dp(12), dp(10))
            background = cardDrawable(surfaceColor, 10)
        }
        val formatLabels = listOf(
            "Best available (MP4)",
            "720p HD (MP4)",
            "480p SD (MP4)",
            "360p Compact (MP4)",
            "Best audio only",
        )
        val formatValues = listOf(
            "best[ext=mp4]/best",
            "best[height<=720][ext=mp4]/best[height<=720]/best",
            "best[height<=480][ext=mp4]/best[height<=480]/best",
            "best[height<=360][ext=mp4]/best[height<=360]/best",
            "bestaudio/best",
        )
        val spinner = Spinner(this).apply {
            adapter = ArrayAdapter(
                this@MainActivity,
                android.R.layout.simple_spinner_dropdown_item,
                formatLabels
            )
            setPadding(dp(4), dp(4), dp(4), dp(4))
            background = cardDrawable(surfaceColor, 10)
        }
        val btnRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val pasteBtn = pillButton("Paste", borderColor, textColor).apply {
            setOnClickListener {
                val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                val clip = cm.primaryClip?.getItemAt(0)?.coerceToText(this@MainActivity)?.toString()
                if (!clip.isNullOrBlank()) {
                    urlInput.setText(clip.trim())
                } else {
                    Toast.makeText(this@MainActivity, "Clipboard is empty", Toast.LENGTH_SHORT).show()
                }
            }
        }
        val downloadBtn = pillButton("Download", accentColor, Color.WHITE).apply {
            setOnClickListener {
                val raw = urlInput.text.toString().trim()
                if (!raw.startsWith("http://") && !raw.startsWith("https://")) {
                    Toast.makeText(this@MainActivity, "Paste a valid http(s) URL", Toast.LENGTH_SHORT).show()
                    return@setOnClickListener
                }
                if (!engineHealth.ok) {
                    Toast.makeText(this@MainActivity, engineHealth.detail, Toast.LENGTH_LONG).show()
                    return@setOnClickListener
                }
                val idx = spinner.selectedItemPosition.coerceIn(0, formatValues.lastIndex)
                DownloadService.enqueue(this@MainActivity, raw, formatValues[idx], formatLabels[idx])
                urlInput.setText("")
                Toast.makeText(this@MainActivity, "Added to queue below", Toast.LENGTH_SHORT).show()
            }
        }
        btnRow.addView(
            pasteBtn,
            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                marginEnd = dp(8)
            }
        )
        btnRow.addView(
            downloadBtn,
            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.7f)
        )
        dlCard.addView(urlInput, lpMarginBottom(8))
        dlCard.addView(spinner, lpMarginBottom(10))
        dlCard.addView(btnRow)
        root.addView(dlCard, lpMarginBottom(12))

        // Live Download Queue Card
        val queueCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(12), dp(14), dp(12))
        }
        val queueHead = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        queueHead.addView(
            TextView(this).apply {
                text = "Download Queue"
                textSize = 15f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(textColor)
            },
            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        )
        queueCountLabel = TextView(this).apply {
            text = "0 items"
            textSize = 11.5f
            setTextColor(mutedColor)
            setPadding(0, 0, dp(8), 0)
        }
        val clearBtn = pillButton("Clear", borderColor, textColor).apply {
            textSize = 11.5f
            minHeight = dp(30)
            minimumHeight = dp(30)
            setPadding(dp(10), dp(4), dp(10), dp(4))
            setOnClickListener { DownloadStore.clearFinished(this@MainActivity) }
        }
        queueHead.addView(queueCountLabel)
        queueHead.addView(clearBtn)
        queueCard.addView(queueHead, lpMarginBottom(10))

        queueContainer = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        queueCard.addView(queueContainer)
        root.addView(queueCard, lpMarginBottom(12))

        // Diagnostics Card
        val diagCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(12), dp(14), dp(12))
        }
        diagCard.addView(
            TextView(this).apply {
                text = "Diagnostics"
                textSize = 14f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(textColor)
            },
            lpMarginBottom(6)
        )
        val abi = Build.SUPPORTED_ABIS.firstOrNull() ?: "unknown"
        diagCard.addView(
            TextView(this).apply {
                text = buildString {
                    appendLine("Android: ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT}) · $abi")
                    appendLine("Engine: ${engineHealth.detail}")
                    append("Folder: ${downloadDir().absolutePath}")
                }
                textSize = 11.5f
                setTextColor(mutedColor)
                setLineSpacing(dp(3).toFloat(), 1f)
            }
        )
        root.addView(diagCard)

        return ScrollView(this).apply {
            setBackgroundColor(bgColor)
            addView(root)
        }
    }

    private fun renderQueue() {
        val list = DownloadStore.snapshot()
        queueCountLabel.text = "${list.size} item${if (list.size == 1) "" else "s"}"
        queueContainer.removeAllViews()

        if (list.isEmpty()) {
            queueContainer.addView(
                TextView(this).apply {
                    text = "No downloads yet. Paste a link above and tap Download."
                    textSize = 12f
                    setTextColor(mutedColor)
                    setPadding(0, dp(4), 0, dp(4))
                }
            )
            return
        }

        for (rec in list) {
            queueContainer.addView(buildQueueRow(rec), lpMarginBottom(8))
        }
    }

    private fun buildQueueRow(rec: DownloadRecord): LinearLayout {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable(surfaceColor, 10)
            setPadding(dp(11), dp(10), dp(11), dp(10))
        }

        val top = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val title = TextView(this).apply {
            text = rec.title
            textSize = 12.5f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(textColor)
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
        }
        val stateColor = when (rec.state) {
            "Completed" -> okColor
            "Failed", "Cancelled" -> errColor
            "Queued" -> warnColor
            else -> accentColor
        }
        val badge = TextView(this).apply {
            text = rec.state
            textSize = 11f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(stateColor)
            setPadding(dp(8), 0, 0, 0)
        }
        top.addView(title, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        top.addView(badge)
        row.addView(top, lpMarginBottom(6))

        val bar = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
            max = 100
            progress = rec.percent.coerceIn(0, 100)
            progressTintList = ColorStateList.valueOf(stateColor)
            progressBackgroundTintList = ColorStateList.valueOf(borderColor)
        }
        row.addView(
            bar,
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(6)).apply {
                bottomMargin = dp(5)
            }
        )

        val metaText = when (rec.state) {
            "Failed" -> rec.error.ifBlank { "Download failed." }
            "Completed" -> "100% · Saved to Downloads/MediaX"
            "Cancelled" -> "Cancelled"
            else -> listOf("${rec.percent}%", rec.formatLabel, rec.speed, rec.eta)
                .filter { it.isNotBlank() }
                .joinToString(" · ")
        }
        val meta = TextView(this).apply {
            text = metaText
            textSize = 11f
            setTextColor(if (rec.state == "Failed") errColor else mutedColor)
            maxLines = 2
            ellipsize = TextUtils.TruncateAt.END
        }
        row.addView(meta, lpMarginBottom(6))

        val actions = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        if (rec.state == "Downloading" || rec.state == "Queued") {
            actions.addView(
                pillButton("Cancel", errColor, Color.WHITE).apply {
                    textSize = 11f
                    minHeight = dp(30)
                    minimumHeight = dp(30)
                    setPadding(dp(10), dp(3), dp(10), dp(3))
                    setOnClickListener { DownloadService.cancel(this@MainActivity, rec.id) }
                }
            )
        } else if (rec.state == "Completed") {
            actions.addView(
                pillButton("Open Downloads", okColor, Color.BLACK).apply {
                    textSize = 11f
                    minHeight = dp(30)
                    minimumHeight = dp(30)
                    setPadding(dp(10), dp(3), dp(10), dp(3))
                    setOnClickListener { openDownloadsFolder(rec.outputPath) }
                }
            )
        } else {
            actions.addView(
                pillButton("Retry", accentColor, Color.WHITE).apply {
                    textSize = 11f
                    minHeight = dp(30)
                    minimumHeight = dp(30)
                    setPadding(dp(10), dp(3), dp(10), dp(3))
                    setOnClickListener {
                        DownloadService.enqueue(this@MainActivity, rec.url, rec.format, rec.formatLabel)
                    }
                }
            )
        }
        row.addView(actions)
        return row
    }

    private fun openDownloadsFolder(filePath: String) {
        try {
            val target = if (filePath.isNotBlank() && File(filePath).exists()) {
                Uri.parse("content://com.android.externalstorage.documents/document/primary%3ADownload%2FMediaX")
            } else {
                Uri.parse("content://com.android.externalstorage.documents/document/primary%3ADownload")
            }
            startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(target, "vnd.android.document/directory"))
        } catch (_: Throwable) {
            Toast.makeText(
                this,
                "Saved in: ${downloadDir().absolutePath}",
                Toast.LENGTH_LONG
            ).show()
        }
    }

    private fun lpMarginBottom(bottomDp: Int): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        ).apply {
            bottomMargin = dp(bottomDp)
        }

    private fun downloadDir(): File {
        val base = Environment.getExternalStoragePublicDirectory(
            Environment.DIRECTORY_DOWNLOADS
        )
        return File(base, "MediaX").apply { mkdirs() }
    }
}
