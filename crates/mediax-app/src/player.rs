//! Embedded video player window (Windows; other desktops open the browser).
//!
//! Opens a separate native window with a WebView2 surface playing the
//! YouTube watch/embed URL — including live streams — so the user can
//! watch inside MediaX instead of switching to a browser. The window runs
//! its own event loop on a dedicated thread, which is safe on Windows
//! (message loops are per-thread) and keeps the Slint UI loop untouched.

use mediax_core::error::{MediaxError, Result};

/// Open `url` in a player window (Windows) or the system browser
/// (Linux/macOS). Returns immediately; the player lives on its own thread
/// until the user closes it.
pub fn open_player(url: &str, title: &str) -> Result<()> {
    if url.is_empty() {
        return Err(MediaxError::Other("no video URL to play".into()));
    }
    #[cfg(target_os = "windows")]
    {
        let url = url.to_string();
        let title = title.to_string();
        std::thread::Builder::new()
            .name("mediax-player".into())
            .spawn(move || run_player_window(&url, &title))
            .map_err(|e| MediaxError::Other(format!("failed to spawn player thread: {}", e)))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = title;
        open::that(url).map_err(|e| MediaxError::Other(format!("browser open failed: {}", e)))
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

#[cfg(target_os = "windows")]
fn run_player_window(url: &str, title: &str) {
    use wry::WebViewBuilder;

    let event_loop = match tao::event_loop::EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            tracing::error!("player event loop failed: {}", e);
            return;
        }
    };
    let window = match tao::window::WindowBuilder::new()
        .with_title(title)
        .with_inner_size(tao::dpi::LogicalSize::new(1024.0, 600.0))
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            tracing::error!("player window failed: {}", e);
            return;
        }
    };

    let webview = match WebViewBuilder::new().with_url(url).build(&window) {
        Ok(wv) => wv,
        Err(e) => {
            tracing::error!("player webview failed: {}", e);
            return;
        }
    };

    event_loop.run(move |event, _target, control_flow| {
        control_flow.set_poll();
        if matches!(
            event,
            tao::event::Event::WindowEvent {
                event: tao::event::WindowEvent::CloseRequested,
                ..
            }
        ) {
            control_flow.set_exit();
        }
        let _ = &webview;
    });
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
}
