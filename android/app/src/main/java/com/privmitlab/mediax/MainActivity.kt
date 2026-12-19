// MainActivity — hosts the native Slint UI and wires the share intent.
//
// Phase 8 scaffold. The Slint UI for Android is the same .slint source as
// desktop (ui/) with a bottom-navigation shell (see ANDROID.md for the
// remaining integration steps). This activity demonstrates:
//  - engine health reporting (Chaquopy + bundled ffmpeg)
//  - receiving a shared URL via ACTION_SEND and starting DownloadService
package com.privmitlab.mediax

import android.os.Bundle
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // Export the app-private dirs the Rust core expects when it is
        // compiled for Android (see platform/android.rs).
        System.setProperty("mediax.data_dir", filesDir.absolutePath)
        System.setProperty("mediax.download_dir", downloadDir().absolutePath)

        if (intent?.action == android.content.Intent.ACTION_SEND) {
            val url = intent.getStringExtra(android.content.Intent.EXTRA_TEXT)
            if (url != null && url.startsWith("http")) {
                DownloadService.start(this, url.trim())
                Toast.makeText(this, "Download started", Toast.LENGTH_SHORT).show()
            }
        }

        val enginesOk = PythonBridge.healthy()
        if (!enginesOk) {
            Toast.makeText(
                this,
                "Download engine is unavailable on this device — see Diagnostics.",
                Toast.LENGTH_LONG
            ).show()
        }
        // Phase-8 next step (tracked in ANDROID.md): mount the Slint Android UI
        // (slint-android crate). The .slint sources are shared with
        // desktop; the bottom navigation shell is defined per ANDROID.md.
        setContentView(android.R.layout.simple_list_item_1)
    }

    private fun downloadDir(): java.io.File {
        val base =
            java.io.Environment.getExternalStoragePublicDirectory(
                java.io.Environment.DIRECTORY_DOWNLOADS
            )
        return java.io.File(base, "MediaX").apply { mkdirs() }
    }
}
