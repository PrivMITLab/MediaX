// PythonBridge — runs yt-dlp inside the Chaquopy-embedded CPython
// runtime. This is the Android execution adapter: the Windows-style
// yt-dlp.exe binary never runs here; instead yt-dlp is pip-installed
// into the APK at build time (see app/build.gradle.kts) and executed as
// a Python module.
//
// Design notes:
// - Every call runs on a background thread owned by DownloadService.
// - Progress is reported as newline-delimited JSON produced by
//   `--progress-template "download:%(progress)j"`, exactly the same
//   structured protocol the Rust core uses on desktop, parsed in
//   DownloadService.
// - Cancellation kills the interpreter thread by calling the hook
//   registered here (Chaquopy runs Python on a JVM thread; thread
//   interruption + Python-level sys.exit via the callback is the
//   practical mechanism).
package com.privmitlab.mediax

import com.chaquo.python.PyObject
import com.chaquo.python.Python

object PythonBridge {

    /** True when the Chaquopy runtime and yt-dlp are importable. */
    fun healthy(): Boolean = try {
        val py = Python.getInstance()
        val ytdlp = py.getModule("yt_dlp")
        ytdlp.callAttr("version", "__version__") != null
    } catch (e: Throwable) {
        false
    }

    /**
     * Extract metadata (single video or flat playlist) and return the raw
     * JSON string, mirroring `yt-dlp --dump-single-json`.
     */
    fun metadata(url: String, flatPlaylist: Boolean): String {
        val py = Python.getInstance()
        val ytdlp = py.getModule("yt_dlp")
        val opts = PyObject.fromJava(mapOf(
            "quiet" to true,
            "no_warnings" to true,
            "dump_single_json" to true,
            "flat_playlist" to flatPlaylist,
        ))
        val info = ytdlp.callAttr("YoutubeDL", opts)
            .callAttr("extract_info", url, !flatPlaylist)
        return ytdlp.callAttr("json.dumps", info).toString()
    }

    /**
     * Run a full download with the given yt-dlp options. `onLine` receives
     * every stdout line (JSON progress objects, phase lines).
     *
     * Returns yt-dlp's exit code (0 = success).
     */
    fun download(url: String, options: Map<String, Any?>, onLine: (String) -> Unit): Int {
        val py = Python.getInstance()
        val ytdlp = py.getModule("mediax_runner") // bundled in assets/python
        return ytdlp.callAttr(
            "run_download", url, PyObject.fromJava(options),
            PyObject.fromJava { line: String -> onLine(line) },
        ).toInt()
    }
}
