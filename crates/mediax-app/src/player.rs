//! Video preview player.
//!
//! The preview is built in two layers so it works on every machine:
//!
//! 1. **Direct stream playback (primary).** On desktop the app resolves a
//!    direct media URL with yt-dlp (`-g`) and plays it inside a native
//!    HTML5 `<video>` element in an embedded WebView2 window. This bypasses
//!    site embed restrictions (YouTube error 150/153) and plays live HLS
//!    streams through hls.js when the platform cannot play HLS natively.
//! 2. **Page fallback.** When a direct stream cannot be resolved, the
//!    watch/embed page is loaded in the embedded window; if the embedded
//!    window itself cannot start (WebView2 runtime missing, etc.) the system
//!    default browser is opened instead and the UI tells the user.
//!
//! Linux/macOS open the system browser (documented in the README).
//! The player thread uses `ControlFlow::Wait` so an idle player window
//! consumes no CPU.

// The embedded player and its HTML builder are only used on Windows (and in
// unit tests); on Linux/macOS the preview hands off to the system browser.
#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

use mediax_core::error::{MediaxError, Result};

/// Where the preview ended up: the embedded window or the system browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerLaunch {
    Embedded,
    Browser,
}

/// Everything the player needs for one preview session.
#[derive(Debug, Clone)]
pub struct PlayRequest {
    pub title: String,
    /// Watch / embed page (used as the browser fallback and as the iframe
    /// source when no direct stream URL is available).
    pub page_url: String,
    /// Direct media URL resolved by yt-dlp (`-g`), when available.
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
}

/// Open the preview: embedded WebView2 player on Windows with a system
/// browser fallback; system browser on Linux/macOS.
pub fn open(req: PlayRequest) -> Result<PlayerLaunch> {
    if req.page_url.is_empty() && req.stream_url.is_none() {
        return Err(MediaxError::Other("no video URL to play".into()));
    }
    #[cfg(target_os = "windows")]
    {
        match embedded::open(&req) {
            Ok(()) => Ok(PlayerLaunch::Embedded),
            Err(e) => {
                tracing::warn!(error = %e, "embedded player unavailable; falling back to system browser");
                let fallback = req.fallback_url();
                open::that(&fallback).map_err(|be| {
                    MediaxError::Other(format!(
                        "embedded player failed ({e}); browser fallback failed ({be})"
                    ))
                })?;
                Ok(PlayerLaunch::Browser)
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let fallback = req.fallback_url();
        open::that(&fallback)
            .map_err(|e| MediaxError::Other(format!("browser open failed: {e}")))?;
        Ok(PlayerLaunch::Browser)
    }
}

/// Build the best playable URL for a fetched video. YouTube IDs use the
/// embed endpoint (plays cleanly inside WebView2, live streams included);
/// everything else loads the source watch page directly.
pub fn playable_url(id: &str, webpage_url: &str, extractor_key: &str) -> String {
    if extractor_key.eq_ignore_ascii_case("youtube") && !id.is_empty() {
        return format!("https://www.youtube.com/embed/{}?autoplay=1", id);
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

/// Build the self-contained HTML document shown in the embedded player.
///
/// * With a direct stream URL: native `<video>` element (HLS handled via
///   `hls.js` when the WebView cannot play `.m3u8` natively).
/// * Without one: full-window iframe of the watch/embed page.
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
  #msg{{position:fixed;left:0;right:0;bottom:0;padding:10px 14px;background:rgba(8,8,18,.88);font-size:12px;display:none}}
</style></head>
<body>
<video id="v" controls autoplay playsinline preload="auto"></video>
<div id="msg"></div>
<script>
const src = {src};
const pageUrl = {page_js};
const v = document.getElementById('v');
const msg = document.getElementById('msg');
function fail(text) {{
  msg.style.display = 'block';
  msg.textContent = text + ' Opening the source page...';
  setTimeout(function () {{ if (pageUrl) location.replace(pageUrl); }}, 1800);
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
v.addEventListener('error', function () {{ fail('Playback error.'); }});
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
  html,body{{margin:0;height:100%;background:#000;overflow:hidden}}
  iframe{{width:100%;height:100%;border:0}}
</style></head>
<body>
<iframe src="{page}" allow="autoplay; encrypted-media; picture-in-picture; fullscreen" allowfullscreen referrerpolicy="strict-origin-when-cross-origin"></iframe>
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
        // Let the preview start playing without a click.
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
            // Wait (not Poll): an idle player window must not busy-spin a core.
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
    fn youtube_urls_use_embed() {
        assert_eq!(
            playable_url("aBcD1234", "https://youtu.be/aBcD1234", "Youtube"),
            "https://www.youtube.com/embed/aBcD1234?autoplay=1"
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
    fn stream_html_contains_video_and_hls_support() {
        let req = PlayRequest {
            title: "Demo <video>".into(),
            page_url: "https://www.youtube.com/embed/x".into(),
            stream_url: Some("https://example.com/video.mp4?a=1&b=2".into()),
        };
        let html = player_html(&req);
        assert!(html.contains("<video id=\"v\""));
        assert!(html.contains("hls.js"));
        assert!(
            html.contains("https://example.com/video.mp4?a=1&amp;b=2")
                || html.contains("https://example.com/video.mp4?a=1&b=2")
        );
        assert!(!html.contains("<video>"));
    }

    #[test]
    fn page_html_uses_escaped_iframe() {
        let req = PlayRequest {
            title: "Page".into(),
            page_url: "https://example.com/watch?v=1&t=2".into(),
            stream_url: None,
        };
        let html = player_html(&req);
        assert!(html.contains("<iframe"));
        assert!(html.contains("https://example.com/watch?v=1&amp;t=2"));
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
