// MainActivity — native dark-themed Android UI hosting the Chaquopy yt-dlp
// download engine, share-intent handler, and live diagnostics card.
package com.privmitlab.mediax

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {

    private val bgColor = Color.parseColor("#0B0F1A")
    private val cardColor = Color.parseColor("#141B2D")
    private val borderColor = Color.parseColor("#25304F")
    private val textColor = Color.parseColor("#EEF2FF")
    private val mutedColor = Color.parseColor("#94A3B8")
    private val accentColor = Color.parseColor("#7C3AED")
    private val okColor = Color.parseColor("#22C55E")
    private val errColor = Color.parseColor("#EF4444")

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Export app-private dirs expected by platform/android.rs.
        System.setProperty("mediax.data_dir", filesDir.absolutePath)
        System.setProperty("mediax.download_dir", downloadDir().absolutePath)

        // Initialize Chaquopy Python and inspect real yt-dlp availability.
        val health = PythonBridge.checkHealth(this)

        if (intent?.action == Intent.ACTION_SEND) {
            val sharedUrl = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim()
            if (!sharedUrl.isNullOrEmpty() && sharedUrl.startsWith("http")) {
                if (health.ok) {
                    DownloadService.start(this, sharedUrl)
                    Toast.makeText(this, "Download started", Toast.LENGTH_SHORT).show()
                } else {
                    Toast.makeText(this, health.detail, Toast.LENGTH_LONG).show()
                }
            }
        }

        setContentView(buildUi(health))
    }

    private fun dp(value: Int): Int = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        value.toFloat(),
        resources.displayMetrics
    ).toInt()

    private fun cardDrawable(): GradientDrawable = GradientDrawable().apply {
        setColor(cardColor)
        cornerRadius = dp(14).toFloat()
        setStroke(dp(1), borderColor)
    }

    private fun buildUi(health: EngineHealth): ScrollView {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bgColor)
            setPadding(dp(18), dp(22), dp(18), dp(24))
        }

        // Header
        val title = TextView(this).apply {
            text = "MediaX"
            textSize = 26f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(textColor)
        }
        val subtitle = TextView(this).apply {
            text = "Download. Convert. Manage."
            textSize = 13f
            setTextColor(mutedColor)
            setPadding(0, dp(2), 0, dp(14))
        }
        root.addView(title)
        root.addView(subtitle)

        // Engine status card
        val statusCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(12), dp(14), dp(12))
        }
        val statusHead = TextView(this).apply {
            text = if (health.ok) "● Engine Ready" else "● Engine Unavailable"
            textSize = 14f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(if (health.ok) okColor else errColor)
        }
        val statusBody = TextView(this).apply {
            text = health.detail
            textSize = 12f
            setTextColor(mutedColor)
            setPadding(0, dp(4), 0, 0)
        }
        statusCard.addView(statusHead)
        statusCard.addView(statusBody)
        root.addView(statusCard, lpMarginBottom(12))

        // Download card
        val dlCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(14), dp(14), dp(14))
        }
        val dlLabel = TextView(this).apply {
            text = "New Download"
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(textColor)
            setPadding(0, 0, 0, dp(8))
        }
        val urlInput = EditText(this).apply {
            hint = "Paste video / audio URL (https://...)"
            setHintTextColor(mutedColor)
            setTextColor(textColor)
            textSize = 13f
            isSingleLine = true
            setPadding(dp(10), dp(10), dp(10), dp(10))
            background = GradientDrawable().apply {
                setColor(bgColor)
                cornerRadius = dp(10).toFloat()
                setStroke(dp(1), borderColor)
            }
        }
        val formatLabels = listOf(
            "Best available (MP4)",
            "720p HD (MP4)",
            "480p SD (MP4)",
            "Best audio",
        )
        val formatValues = listOf(
            "best[ext=mp4]/best",
            "best[height<=720][ext=mp4]/best[height<=720]/best",
            "best[height<=480][ext=mp4]/best[height<=480]/best",
            "bestaudio/best",
        )
        val spinner = Spinner(this).apply {
            adapter = ArrayAdapter(
                this@MainActivity,
                android.R.layout.simple_spinner_dropdown_item,
                formatLabels
            )
            setPadding(0, dp(6), 0, dp(6))
        }
        val btnRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val pasteBtn = Button(this).apply {
            text = "Paste"
            setTextColor(textColor)
            background = GradientDrawable().apply {
                setColor(borderColor)
                cornerRadius = dp(10).toFloat()
            }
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
        val downloadBtn = Button(this).apply {
            text = "Download"
            setTextColor(Color.WHITE)
            background = GradientDrawable().apply {
                setColor(accentColor)
                cornerRadius = dp(10).toFloat()
            }
            setOnClickListener {
                val raw = urlInput.text.toString().trim()
                if (!raw.startsWith("http://") && !raw.startsWith("https://")) {
                    Toast.makeText(this@MainActivity, "Paste a valid http(s) URL", Toast.LENGTH_SHORT).show()
                    return@setOnClickListener
                }
                if (!health.ok) {
                    Toast.makeText(this@MainActivity, health.detail, Toast.LENGTH_LONG).show()
                    return@setOnClickListener
                }
                val idx = spinner.selectedItemPosition.coerceIn(0, formatValues.lastIndex)
                DownloadService.start(this@MainActivity, raw, formatValues[idx])
                Toast.makeText(this@MainActivity, "Queued — check notifications", Toast.LENGTH_SHORT).show()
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
            LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.5f)
        )

        dlCard.addView(dlLabel)
        dlCard.addView(urlInput, lpMarginBottom(8))
        dlCard.addView(spinner, lpMarginBottom(10))
        dlCard.addView(btnRow)
        root.addView(dlCard, lpMarginBottom(12))

        // Diagnostics card
        val diagCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = cardDrawable()
            setPadding(dp(14), dp(12), dp(14), dp(12))
        }
        val diagHead = TextView(this).apply {
            text = "Diagnostics"
            textSize = 14f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(textColor)
        }
        val abi = Build.SUPPORTED_ABIS.firstOrNull() ?: "unknown"
        val diagBody = TextView(this).apply {
            text = buildString {
                appendLine("Android: ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT})")
                appendLine("ABI: $abi")
                appendLine("yt-dlp: ${health.ytDlpVersion ?: "unavailable"}")
                append("Downloads: ${downloadDir().absolutePath}")
            }
            textSize = 12f
            setTextColor(mutedColor)
            setPadding(0, dp(6), 0, 0)
        }
        diagCard.addView(diagHead)
        diagCard.addView(diagBody)
        root.addView(diagCard)

        return ScrollView(this).apply {
            setBackgroundColor(bgColor)
            addView(root)
        }
    }

    private fun lpMarginBottom(bottomDp: Int): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.WRAP_CONTENT
        ).apply {
            bottomMargin = dp(bottomDp)
        }

    private fun downloadDir(): java.io.File {
        val base = Environment.getExternalStoragePublicDirectory(
            Environment.DIRECTORY_DOWNLOADS
        )
        return java.io.File(base, "MediaX").apply { mkdirs() }
    }
}
