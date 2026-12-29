# MediaX Browser Bridge (MV3 Extension)

Send links, videos, audio, images, and the active tab directly from **Chrome**, **Edge**, or **Brave** to your local **MediaX** desktop app.

## Install (Unpacked)

1. Open your browser's extensions page:
   - Chrome: `chrome://extensions`
   - Brave: `brave://extensions`
   - Edge: `edge://extensions`
2. Enable **Developer mode** (top-right toggle).
3. Click **Load unpacked** and select this folder: `extensions/mediax-browser/`.
4. Open **MediaX → Settings → Browser integration** and click **Copy token**.
5. Click the **MediaX** toolbar icon, paste the token, and click **Save token**.

## Features

- **Right-click → `Download with MediaX`** on any link, video, audio element, image, or page.
- **Toolbar badge feedback**: green `OK` when queued, red `!` on error (auto-clears after 3.5 seconds).
- **Popup quick send**: send the current tab or paste any `http(s)` URL (press `Enter` to send).
- **Live status indicator**: checks `http://127.0.0.1:41923/api/health` with a manual refresh button.
- **Token privacy**: show/hide toggle; stored only in local browser storage (`chrome.storage.local`).

## Security Model

- Connects **only** to `http://127.0.0.1:41923` (strict loopback binding, never exposed to LAN/internet).
- Every `POST /api/download` requires your random 32-hex `X-MediaX-Token` (verified in constant time by MediaX).
- MediaX validates all incoming URLs with `validate_url()` before adding them to the queue.
- CORS is limited strictly to `chrome-extension://` and `moz-extension://` origins.

## Troubleshooting

- **Status shows `Offline`**: Make sure the MediaX desktop app is running, then click `↻`.
- **`Invalid or missing X-MediaX-Token`**: Re-copy the token from **MediaX → Settings → Browser integration** and save it in the popup.
- **No warning/icon after updating files**: Click **Reload (↻)** on the MediaX card in `chrome://extensions` / `brave://extensions`.
