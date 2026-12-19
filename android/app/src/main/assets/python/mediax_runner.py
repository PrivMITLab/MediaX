# mediax_runner — thin Python wrapper executed inside the Chaquopy runtime.
#
# Runs yt-dlp as a library with stdout redirected line-by-line to a
# Kotlin callback, so the Android service receives the same structured
# JSON progress protocol the Rust desktop core parses.

import json
import sys
import threading

import yt_dlp


def _hook(line_sink):
    def _print(line):
        try:
            line_sink(line)
        except Exception:
            pass  # never let UI errors abort a download
    return _print


def run_download(url, options, line_sink):
    """Run one yt-dlp download. Returns yt-dlp's exit code as int.

    options: dict of yt-dlp params (already built by Kotlin).
    line_sink: callable(str) invoked for every stdout line.
    """
    opts = dict(options or {})
    opts.setdefault("quiet", True)
    opts.setdefault("no_warnings", True)

    code = 0

    def _run():
        nonlocal code
        try:
            with yt_dlp.YoutubeDL(opts) as ydl:
                ydl.download([url])
        except yt_dlp.utils.DownloadError as e:
            _hook(line_sink)(f"ERROR: {e}")
            code = 1
        except Exception as e:  # noqa: BLE001 - report everything to the UI
            _hook(line_sink)(f"ERROR: {e}")
            code = 2

    # Redirect Python-level stdout so yt-dlp's normal prints (progress
    # lines written to stdout) reach the Kotlin callback.
    original = sys.stdout

    class _Sink:
        def write(self, data):
            for chunk in data.splitlines():
                if chunk.strip():
                    _hook(line_sink)(chunk)
            return len(data)

        def flush(self):
            pass

    sys.stdout = _Sink()
    try:
        thread = threading.Thread(target=_run)
        thread.start()
        thread.join()
    finally:
        sys.stdout = original
    return code
