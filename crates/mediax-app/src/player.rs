//! Video preview player.
//!
//! Playback priority (designed to avoid YouTube Error 150/153 embed blocks):
//!
//! 1. **VLC playback engine (primary).** If VLC is installed (`find_vlc()`),
//!    MediaX launches VLC with the direct stream URL resolved by `yt-dlp -g`
//!    (or the watch page / local file path). Users get full native controls:
//!    play/pause, seek, volume, speed, subtitles, audio tracks, and fullscreen.
//! 2. **Embedded WebView2 `<video>` player (Windows fallback).** When VLC is
//!    not installed and a direct stream URL was resolved, MediaX opens a native
//!    HTML5 `<video>` window with `hls.js` support for live HLS streams.
//! 3. **System default browser (last resort).** Always opens the real watch
//!    page (`https://www.youtube.com/watch?v=...`), never `/embed/<id>`.

#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

use mediax_core::error::{MediaxError, Result};

/// Where the preview ended up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerLaunch {
    Vlc,
    Embedded,
    Browser,
}

/// Everything the player needs for one preview session.
#[derive(Debug, Clone)]
pub struct PlayRequest {
    pub title: String,
    /// Real watch page URL (used as browser fallback — never `/embed/`).
    pub page_url: String,
    /// Direct media URL resolved by `yt-dlp -g`, when available.
    pub stream_url: Option<String>,
}

impl PlayRequest {
    fn fallback_url(&self) -> String {
        if self.page_url.is_empty() {
            self.stream_url.clone().unwrap_or_default()
        } else {
            self.page_url.clone()
        }
    }

    fn vlc_target(&self) -> String {
        if let Some(stream) = self.stream_url.as_deref().filter(|s| !s.is_empty()) {
            stream.to_string()
        } else {
            self.page_url.clone()
        }
    }
}

/// Build VLC CLI arguments safely (no shell interpolation).
pub fn vlc_args(req: &PlayRequest) -> Vec<String> {
    let mut args = vec![
        "--no-video-title-show".to_string(),
        "--network-caching=2000".to_string(),
    ];
    if !req.title.trim().is_empty() {
        args.push(format!("--meta-title={}", req.title.trim()));
    }
    if !req.page_url.is_empty() && req.page_url.starts_with("http") {
        args.push(format!("--http-referrer={}", req.page_url));
    }
    args.push(req.vlc_target());
    args
}

/// Open the preview using VLC first (only when we have a direct stream URL —
/// VLC's built-in YouTube Lua fails on raw watch URLs and shows 00:00), then
/// embedded WebView2 (Windows), then the system default browser.
pub fn open(req: PlayRequest) -> Result<PlayerLaunch> {
    if req.page_url.is_empty() && req.stream_url.is_none() {
        return Err(MediaxError::Other("no video URL to play".into()));
    }

    let has_direct_stream = req.stream_url.as_deref().is_some_and(|s| !s.is_empty());

    // 1. Prefer VLC when installed AND we have a direct stream URL.
    if has_direct_stream {
        if let Some(vlc_path) = mediax_core::platform::find_vlc() {
            let args = vlc_args(&req);
            match std::process::Command::new(&vlc_path)
                .args(&args)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                Ok(_) => return Ok(PlayerLaunch::Vlc),
                Err(e) => {
                    tracing::warn!(error = %e, "VLC launch failed; falling back");
                }
            }
        }
    }

    // 2. Embedded HTML5 <video> player on Windows when we have a direct stream.
    #[cfg(target_os = "windows")]
    if req.stream_url.as_deref().is_some_and(|s| !s.is_empty()) {
        match embedded::open(&req) {
            Ok(()) => return Ok(PlayerLaunch::Embedded),
            Err(e) => {
                tracing::warn!(error = %e, "embedded player unavailable; falling back to system browser");
            }
        }
    }

    // 3. Open the real watch URL in the system default browser.
    let fallback = req.fallback_url();
    open::that(&fallback).map_err(|e| MediaxError::Other(format!("browser open failed: {e}")))?;
    Ok(PlayerLaunch::Browser)
}

/// Build the best watch URL for a fetched video.
/// Always uses the real watch page for YouTube (`watch?v=`) instead of
/// `/embed/` to prevent YouTube Error 153 configuration failures.
pub fn playable_url(id: &str, webpage_url: &str, extractor_key: &str) -> String {
    if extractor_key.eq_ignore_ascii_case("youtube") && !id.is_empty() {
        return format!("https://www.youtube.com/watch?v={}", id);
    }
    webpage_url.to_string()
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn js_string(s: &str) -> String {
    serde_json::to_string(s)
        .unwrap_or_else(|_| "\"\"".to_string())
        .replace('<', "\\u003c")
}

/// Build the self-contained HTML document shown in the embedded WebView2 player.
pub fn player_html(req: &PlayRequest) -> String {
    let page = escape_html(&req.fallback_url());
    if let Some(stream) = req.stream_url.as_deref().filter(|s| !s.is_empty()) {
        let src = js_string(stream);
        let page_js = js_string(&req.fallback_url());
        format!(
            r#"<!doctype html>
<html><head><meta charset="utf-8"><title>{title}</title>
<style>
  html,body{{margin:0;height:100%;background:#07070f;color:#e8e8f2;font-family:"Segoe UI",system-ui,sans-serif;overflow:hidden}}
  video{{width:100%;height:100%;background:#000;outline:none}}
  #msg{{position:fixed;left:0;right:0;bottom:0;padding:12px 16px;background:rgba(8,8,18,.92);font-size:13px;display:none;gap:12px;align-items:center}}
  #msg a{{color:#a78bfa;font-weight:600}}
</style></head>
<body>
<video id="v" controls autoplay playsinline preload="auto"></video>
<div id="msg"><span id="err"></span> <a id="lnk" href="{page}">Open watch page</a></div>
<script>
const src = {src};
const pageUrl = {page_js};
const v = document.getElementById('v');
const msg = document.getElementById('msg');
const err = document.getElementById('err');
const lnk = document.getElementById('lnk');
if (pageUrl) lnk.href = pageUrl;
function fail(text) {{
  msg.style.display = 'flex';
  err.textContent = text;
}}
function attach() {{
  const isHls = /\.m3u8(\?|$)/i.test(src);
  if (isHls && !v.canPlayType('application/vnd.apple.mpegurl')) {{
    const s = document.createElement('script');
    s.src = 'https://cdn.jsdelivr.net/npm/hls.js@1/dist/hls.min.js';
    s.onload = function () {{
      try {{
        if (window.Hls && Hls.isSupported()) {{
          const h = new Hls({{ enableWorker: true }});
          h.on(Hls.Events.ERROR, function (_e, d) {{ if (d && d.fatal) fail('Stream error.'); }});
          h.loadSource(src);
          h.attachMedia(v);
          return;
        }}
      }} catch (e) {{}}
      v.src = src;
    }};
    s.onerror = function () {{ v.src = src; }};
    document.head.appendChild(s);
  }} else {{
    v.src = src;
  }}
  const p = v.play();
  if (p && p.catch) p.catch(function () {{}});
}}
v.addEventListener('error', function () {{ fail('Playback failed in WebView2. Install VLC for best playback or open the watch page.'); }});
attach();
</script>
</body></html>"#,
            title = escape_html(&req.title),
        )
    } else {
        format!(
            r#"<!doctype html>
<html><head><meta charset="utf-8"><title>{title}</title>
<style>
  html,body{{margin:0;height:100%;display:flex;align-items:center;justify-content:center;background:#07070f;color:#e8e8f2;font-family:"Segoe UI",system-ui,sans-serif}}
  .box{{text-align:center;max-width:460px;padding:24px}}
  a{{color:#a78bfa;font-weight:600}}
</style></head>
<body>
<div class="box">
  <h3>No direct stream available</h3>
  <p>Install VLC for full playback controls, or open the original watch page directly.</p>
  <p><a href="{page}">Open watch page</a></p>
</div>
</body></html>"#,
            title = escape_html(&req.title),
        )
    }
}

#[cfg(target_os = "windows")]
mod embedded {
    //! Embedded WebView2 window on its own thread + event loop.

    use super::PlayRequest;
    use std::sync::mpsc;

    pub fn open(req: &PlayRequest) -> std::result::Result<(), String> {
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--autoplay-policy=no-user-gesture-required",
        );
        let html = super::player_html(req);
        let title = req.title.clone();
        let (tx, rx) = mpsc::channel::<std::result::Result<(), String>>();
        std::thread::Builder::new()
            .name("mediax-player".into())
            .spawn(move || run_window(&html, &title, tx))
            .map_err(|e| format!("failed to spawn player thread: {e}"))?;
        match rx.recv_timeout(std::time::Duration::from_secs(20)) {
            Ok(result) => result,
            Err(_) => Err("embedded player did not start in time".into()),
        }
    }

    fn run_window(html: &str, title: &str, ready: mpsc::Sender<std::result::Result<(), String>>) {
        use wry::WebViewBuilder;

        let event_loop = tao::event_loop::EventLoop::new();
        let window = match tao::window::WindowBuilder::new()
            .with_title(title)
            .with_inner_size(tao::dpi::LogicalSize::new(1024.0, 600.0))
            .with_min_inner_size(tao::dpi::LogicalSize::new(480.0, 320.0))
            .build(&event_loop)
        {
            Ok(w) => w,
            Err(e) => {
                let _ = ready.send(Err(format!("could not create player window: {e}")));
                return;
            }
        };

        let webview = match WebViewBuilder::new().with_html(html).build(&window) {
            Ok(wv) => wv,
            Err(e) => {
                let _ = ready.send(Err(format!("could not start WebView2 player: {e}")));
                return;
            }
        };
        let _ = ready.send(Ok(()));

        event_loop.run(move |event, _target, control_flow| {
            *control_flow = tao::event_loop::ControlFlow::Wait;
            if matches!(
                event,
                tao::event::Event::WindowEvent {
                    event: tao::event::WindowEvent::CloseRequested,
                    ..
                }
            ) {
                *control_flow = tao::event_loop::ControlFlow::Exit;
            }
            let _ = &webview;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_urls_use_watch_page_not_embed() {
        assert_eq!(
            playable_url("aBcD1234", "https://youtu.be/aBcD1234", "Youtube"),
            "https://www.youtube.com/watch?v=aBcD1234"
        );
    }

    #[test]
    fn other_extracts_use_source_page() {
        assert_eq!(
            playable_url("x", "https://vimeo.com/123", "Vimeo"),
            "https://vimeo.com/123"
        );
    }

    #[test]
    fn vlc_args_prefer_direct_stream() {
        let req = PlayRequest {
            title: "Demo".into(),
            page_url: "https://www.youtube.com/watch?v=x".into(),
            stream_url: Some("https://cdn.example.com/v.mp4".into()),
        };
        let args = vlc_args(&req);
        assert!(args.contains(&"--no-video-title-show".to_string()));
        assert!(args.contains(&"--meta-title=Demo".to_string()));
        assert_eq!(args.last().unwrap(), "https://cdn.example.com/v.mp4");
    }

    #[test]
    fn stream_html_contains_video_and_hls_support() {
        let req = PlayRequest {
            title: "Demo <video>".into(),
            page_url: "https://www.youtube.com/watch?v=x".into(),
            stream_url: Some("https://example.com/video.mp4?a=1&b=2".into()),
        };
        let html = player_html(&req);
        assert!(html.contains("<video id=\"v\""));
        assert!(html.contains("hls.js"));
        assert!(!html.contains("/embed/"));
    }

    #[test]
    fn page_html_without_stream_never_embeds() {
        let req = PlayRequest {
            title: "Page".into(),
            page_url: "https://www.youtube.com/watch?v=1".into(),
            stream_url: None,
        };
        let html = player_html(&req);
        assert!(!html.contains("<iframe"));
        assert!(html.contains("https://www.youtube.com/watch?v=1"));
    }

    #[test]
    fn fallback_url_prefers_page_url() {
        let req = PlayRequest {
            title: "t".into(),
            page_url: "https://example.com/page".into(),
            stream_url: Some("https://cdn.example.com/stream.mp4".into()),
        };
        assert_eq!(req.fallback_url(), "https://example.com/page");
    }

    #[test]
    fn js_string_escapes_script_tags() {
        let s = js_string("https://x/</script>");
        assert!(!s.contains("</script>"));
        assert!(s.contains("\\u003c"));
    }
}
