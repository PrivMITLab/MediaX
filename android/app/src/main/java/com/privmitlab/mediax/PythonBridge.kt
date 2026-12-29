// PythonBridge — runs yt-dlp inside the Chaquopy-embedded CPython
// runtime. This is the Android execution adapter: the Windows-style
// yt-dlp.exe binary never runs here; instead yt-dlp is pip-installed
// into the APK at build time (see app/build.gradle.kts) and executed as
// a Python module.
package com.privmitlab.mediax

import android.content.Context
import com.chaquo.python.PyObject
import com.chaquo.python.Python
import com.chaquo.python.android.AndroidPlatform

data class EngineHealth(
    val ok: Boolean,
    val ytDlpVersion: String?,
    val detail: String,
)

object PythonBridge {

    /** Start the Chaquopy runtime once per process. */
    fun ensureStarted(context: Context) {
        if (!Python.isStarted()) {
            Python.start(AndroidPlatform(context.applicationContext))
        }
    }

    /** Check whether Chaquopy and `yt_dlp` are available and return exact diagnostics. */
    fun checkHealth(context: Context): EngineHealth = try {
        ensureStarted(context)
        val py = Python.getInstance()
        val versionMod = py.getModule("yt_dlp.version")
        val version = versionMod.get("__version__")?.toString()?.trim()
        if (!version.isNullOrEmpty()) {
            EngineHealth(true, version, "Ready — yt-dlp $version (Chaquopy Python)")
        } else {
            EngineHealth(false, null, "yt_dlp imported, but __version__ was empty.")
        }
    } catch (e: Throwable) {
        val msg = e.message?.take(180) ?: e.javaClass.simpleName
        EngineHealth(false, null, "Engine error: $msg")
    }

    /** Backwards-compatible boolean health check. */
    fun healthy(context: Context): Boolean = checkHealth(context).ok

    /**
     * Extract metadata (single video or flat playlist) and return the raw
     * JSON string, mirroring `yt-dlp --dump-single-json`.
     */
    fun metadata(context: Context, url: String, flatPlaylist: Boolean): String {
        ensureStarted(context)
        val py = Python.getInstance()
        val ytdlp = py.getModule("yt_dlp")
        val jsonMod = py.getModule("json")
        val opts = PyObject.fromJava(
            mapOf(
                "quiet" to true,
                "no_warnings" to true,
                "dump_single_json" to true,
                "flat_playlist" to flatPlaylist,
            )
        )
        val info = ytdlp.callAttr("YoutubeDL", opts)
            .callAttr("extract_info", url, !flatPlaylist)
        return jsonMod.callAttr("dumps", info).toString()
    }

    /**
     * Run a full download with the given yt-dlp options. `onLine` receives
     * every stdout line (JSON progress objects, phase lines).
     *
     * Returns yt-dlp's exit code (0 = success).
     */
    fun download(
        context: Context,
        url: String,
        options: Map<String, Any?>,
        onLine: (String) -> Unit,
    ): Int {
        ensureStarted(context)
        val py = Python.getInstance()
        val runner = py.getModule("mediax_runner") // bundled in assets/python
        return runner.callAttr(
            "run_download",
            url,
            PyObject.fromJava(options),
            PyObject.fromJava { line: String -> onLine(line) },
        ).toInt()
    }
}
