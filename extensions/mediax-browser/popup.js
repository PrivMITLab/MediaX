const BRIDGE_URL = "http://127.0.0.1:41923";

const MODE_OPTIONS = {
  video: [
    ["best", "Best available quality"],
    ["2160", "4K (2160p)"],
    ["1440", "1440p QHD"],
    ["1080", "1080p Full HD"],
    ["720", "720p HD"],
    ["480", "480p SD"],
    ["360", "360p Compact"],
  ],
  audio: [
    ["mp3", "MP3 (Best / 320k)"],
    ["m4a", "M4A / AAC"],
    ["flac", "FLAC (Lossless)"],
    ["wav", "WAV (Uncompressed)"],
  ],
  image: [["original", "Original / Thumbnail"]],
};

const dotEl = document.getElementById("dot");
const statusTextEl = document.getElementById("statusText");
const refreshBtnEl = document.getElementById("refreshBtn");
const previewCardEl = document.getElementById("previewCard");
const previewThumbEl = document.getElementById("previewThumb");
const previewTitleEl = document.getElementById("previewTitle");
const previewHostEl = document.getElementById("previewHost");
const urlInputEl = document.getElementById("urlInput");
const qualitySelectEl = document.getElementById("qualitySelect");
const sendBtnEl = document.getElementById("sendBtn");
const msgEl = document.getElementById("msg");
const queueListEl = document.getElementById("queueList");
const queueCountEl = document.getElementById("queueCount");
const scanCountEl = document.getElementById("scanCount");
const scanResultsEl = document.getElementById("scanResults");
const scanBtns = Array.from(document.querySelectorAll(".scan-btn[data-scan]"));
const tokenDetailsEl = document.getElementById("tokenDetails");
const tokenInputEl = document.getElementById("tokenInput");
const toggleTokenBtnEl = document.getElementById("toggleTokenBtn");
const saveBtnEl = document.getElementById("saveBtn");
const openAppBtnEl = document.getElementById("openAppBtn");
const pillEls = Array.from(document.querySelectorAll(".pill[data-mode]"));

let currentMode = "video";
let pollTimer = null;
let activeTabId = null;

function setStatus(ok, text) {
  dotEl.className = `dot ${ok ? "ok" : "err"}`;
  statusTextEl.textContent = text;
}

function setMsg(kind, text) {
  msgEl.className = kind || "";
  msgEl.textContent = text;
}

function escapeHtml(str) {
  return String(str || "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function safeHttpUrl(raw) {
  try {
    const u = new URL(String(raw || "").trim());
    if (u.protocol === "https:" || u.protocol === "http:") {
      return u.href;
    }
  } catch {}
  return "";
}

function extractYouTubeId(url) {
  try {
    const u = new URL(url);
    const h = u.hostname.toLowerCase();
    if (h === "youtu.be" || h === "www.youtu.be") {
      const id = u.pathname.replace("/", "").trim();
      return /^[A-Za-z0-9_-]{11}$/.test(id) ? id : null;
    }
    if (h === "youtube.com" || h.endsWith(".youtube.com")) {
      const v = u.searchParams.get("v");
      if (v && /^[A-Za-z0-9_-]{11}$/.test(v)) return v;
      const m = u.pathname.match(/\/(?:shorts|embed|live)\/([A-Za-z0-9_-]{11})/);
      return m ? m[1] : null;
    }
  } catch {}
  return null;
}

function updatePreview(url, title, thumbUrl) {
  if (!url) {
    previewCardEl.hidden = true;
    return;
  }
  let host = "";
  try {
    host = new URL(url).hostname.replace(/^www\./, "");
  } catch {}
  const ytId = extractYouTubeId(url);
  const directImg = /\.(png|jpe?g|webp|gif|avif)(\?|$)/i.test(url);
  const finalThumb = safeHttpUrl(
    thumbUrl ||
      (ytId ? `https://i.ytimg.com/vi/${ytId}/hqdefault.jpg` : directImg ? url : "")
  );
  previewTitleEl.textContent = title || url;
  previewHostEl.textContent = host || "Detected link";
  if (finalThumb) {
    previewThumbEl.setAttribute("src", finalThumb);
    previewThumbEl.style.display = "block";
  } else {
    previewThumbEl.removeAttribute("src");
    previewThumbEl.style.display = "none";
  }
  previewCardEl.hidden = false;
}

function setMode(mode) {
  currentMode = MODE_OPTIONS[mode] ? mode : "video";
  for (const el of pillEls) {
    el.classList.toggle("active", el.dataset.mode === currentMode);
  }
  qualitySelectEl.innerHTML = MODE_OPTIONS[currentMode]
    .map(([val, label]) => `<option value="${val}">${label}</option>`)
    .join("");
}

async function getToken() {
  const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
  return (mediaxToken || "").trim();
}

async function checkHealth() {
  try {
    const resp = await fetch(`${BRIDGE_URL}/api/health`);
    setStatus(resp.ok, resp.ok ? "Connected" : "Offline");
    return resp.ok;
  } catch {
    setStatus(false, "Offline");
    return false;
  }
}

async function refreshQueue() {
  const token = await getToken();
  if (!token) return;
  try {
    const resp = await fetch(`${BRIDGE_URL}/api/queue`, {
      headers: { "X-MediaX-Token": token },
    });
    if (!resp.ok) return;
    const data = await resp.json();
    const items = Array.isArray(data.items) ? data.items : [];
    const totalSpeed = String(data.total_speed_label || "0 B/s");
    queueCountEl.textContent =
      totalSpeed !== "0 B/s"
        ? `${totalSpeed} · ${items.length} item${items.length === 1 ? "" : "s"}`
        : `${items.length} item${items.length === 1 ? "" : "s"}`;
    if (!items.length) {
      queueListEl.textContent = "No active downloads.";
      return;
    }
    queueListEl.innerHTML = items
      .map((it) => {
        const pct = Math.max(0, Math.min(100, Number(it.progress || 0)));
        const st = String(it.state || "");
        const stClass =
          st === "Failed" || st === "Cancelled"
            ? "err"
            : st === "Queued" || st === "Paused"
              ? "wait"
              : "";
        const rawEta = String(it.eta || "").replace(/^ETA\s+/i, "").trim();
        const showEta = rawEta && rawEta !== "--:--" && rawEta !== "--" && st !== "Completed";
        const speedText = String(it.speed || "").trim();
        const rightMeta = [
          speedText && speedText !== "--" ? escapeHtml(speedText) : "",
          showEta ? "ETA " + escapeHtml(rawEta) : "",
        ]
          .filter(Boolean)
          .join(" · ");
        return `
          <div class="q-item">
            <div class="q-top">
              <span class="q-title" title="${escapeHtml(it.title)}">${escapeHtml(it.title)}</span>
              <span class="q-state ${stClass}">${escapeHtml(st)}</span>
            </div>
            <div class="bar"><i style="width:${pct.toFixed(1)}%"></i></div>
            <div class="q-meta">
              <span>${pct.toFixed(0)}%${it.size ? " · " + escapeHtml(it.size) : ""}</span>
              <span>${rightMeta}</span>
            </div>
          </div>`;
      })
      .join("");
  } catch {}
}

async function enqueueUrl(url, mode, quality) {
  const clean = (url || "").trim();
  if (!clean) {
    setMsg("err", "Enter or open a valid http(s) URL.");
    return;
  }
  const token = await getToken();
  if (!token) {
    tokenDetailsEl.open = true;
    setMsg("err", "Paste your MediaX token below first.");
    return;
  }
  setMsg("", "Sending…");
  try {
    const resp = await fetch(`${BRIDGE_URL}/api/download`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-MediaX-Token": token,
      },
      body: JSON.stringify({ url: clean, mode, quality }),
    });
    if (!resp.ok) {
      const err = await resp.json().catch(() => ({}));
      setMsg("err", err.error || `Error HTTP ${resp.status}`);
      return;
    }
    setMsg("ok", mode === "image" ? "Saving image in MediaX!" : "Queued in MediaX!");
    await refreshQueue();
  } catch {
    setStatus(false, "Offline");
    setMsg("err", "MediaX is not running on 127.0.0.1:41923.");
  }
}

async function scanActivePage(kind) {
  for (const b of scanBtns) b.classList.toggle("active", b.dataset.scan === kind);
  if (!activeTabId || !chrome.scripting) {
    scanCountEl.textContent = "Reload ext";
    return;
  }
  scanCountEl.textContent = "Scanning…";
  scanResultsEl.hidden = false;
  scanResultsEl.textContent = "";
  try {
    const [res] = await chrome.scripting.executeScript({
      target: { tabId: activeTabId },
      args: [kind],
      func: (mode) => {
        const seen = new Set();
        const out = [];
        const add = (url, label, thumb) => {
          if (!url || !/^https?:\/\//i.test(url) || seen.has(url)) return;
          seen.add(url);
          out.push({ url, label: label || url, thumb: thumb || "" });
        };
        if (mode === "images") {
          for (const img of document.querySelectorAll("img")) {
            if (img.naturalWidth >= 100 && img.naturalHeight >= 80) {
              add(img.currentSrc || img.src, img.alt || `${img.naturalWidth}×${img.naturalHeight}`, img.currentSrc || img.src);
            }
          }
        } else if (mode === "videos") {
          for (const v of document.querySelectorAll("video, video source")) {
            add(v.currentSrc || v.src, v.getAttribute("title") || "Page video", "");
          }
          for (const a of document.querySelectorAll("a[href]")) {
            if (/(youtube\.com\/watch|youtu\.be\/|instagram\.com\/(p|reel)|facebook\.com\/.*video|\.(mp4|webm|mkv|mov)(\?|$))/i.test(a.href)) {
              add(a.href, a.textContent.trim().slice(0, 60) || a.href, "");
            }
          }
        } else {
          for (const a of document.querySelectorAll("a[href]")) {
            if (/\.(mp4|mkv|webm|mp3|m4a|flac|wav|zip|rar|7z|exe|msi|apk|pdf|tar\.gz)(\?|$)/i.test(a.href)) {
              add(a.href, a.textContent.trim().slice(0, 60) || a.href.split("/").pop(), "");
            }
          }
        }
        return out.slice(0, 20);
      },
    });
    const list = Array.isArray(res && res.result) ? res.result : [];
    scanCountEl.textContent = `${list.length} found`;
    if (!list.length) {
      scanResultsEl.innerHTML = `<div style="font-size:11px;color:var(--muted);padding:4px 0;">No matching ${escapeHtml(kind)} found on this tab.</div>`;
      return;
    }
    const modeForKind = kind === "images" ? "image" : "video";
    const qualityForKind = kind === "images" ? "original" : "best";
    scanResultsEl.textContent = "";
    for (const item of list) {
      const row = document.createElement("div");
      row.className = "scan-item";
      const safeThumb = safeHttpUrl(item.thumb);
      if (safeThumb) {
        const img = document.createElement("img");
        img.src = safeThumb;
        img.alt = "";
        row.appendChild(img);
      }
      const label = document.createElement("span");
      label.className = "scan-item-label";
      label.title = String(item.url || "");
      label.textContent = String(item.label || item.url || "");
      row.appendChild(label);
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "scan-send";
      btn.textContent = "Send";
      btn.addEventListener("click", () => {
        enqueueUrl(item.url, modeForKind, qualityForKind);
      });
      row.appendChild(btn);
      scanResultsEl.appendChild(row);
    }
  } catch {
    scanCountEl.textContent = "Blocked";
    scanResultsEl.innerHTML = `<div style="font-size:11px;color:var(--muted);padding:4px 0;">Browser restricts scanning this page.</div>`;
  }
}

async function init() {
  setMode("video");
  const token = await getToken();
  if (token) {
    tokenInputEl.value = token;
  } else {
    tokenDetailsEl.open = true;
  }

  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (tab && tab.url && /^https?:\/\//i.test(tab.url)) {
      activeTabId = tab.id;
      urlInputEl.value = tab.url;
      updatePreview(tab.url, tab.title || "", "");
      // Opportunistically fetch og:image for non-YouTube pages.
      if (!extractYouTubeId(tab.url) && chrome.scripting) {
        chrome.scripting
          .executeScript({
            target: { tabId: tab.id },
            func: () => {
              const og = document.querySelector('meta[property="og:image"]');
              return og ? og.content : "";
            },
          })
          .then((res) => {
            const ogUrl = res && res[0] && res[0].result;
            if (ogUrl) updatePreview(tab.url, tab.title || "", ogUrl);
          })
          .catch(() => {});
      }
    }
  } catch {}

  const ok = await checkHealth();
  if (ok) await refreshQueue();
  pollTimer = window.setInterval(refreshQueue, 1500);
}

for (const el of pillEls) {
  el.addEventListener("click", () => setMode(el.dataset.mode));
}
for (const b of scanBtns) {
  b.addEventListener("click", () => scanActivePage(b.dataset.scan));
}

urlInputEl.addEventListener("input", () => updatePreview(urlInputEl.value.trim(), "", ""));

refreshBtnEl.addEventListener("click", async () => {
  const ok = await checkHealth();
  if (ok) await refreshQueue();
});

toggleTokenBtnEl.addEventListener("click", () => {
  const hidden = tokenInputEl.type === "password";
  tokenInputEl.type = hidden ? "text" : "password";
  toggleTokenBtnEl.textContent = hidden ? "Hide" : "Show";
});

saveBtnEl.addEventListener("click", async () => {
  const token = tokenInputEl.value.trim();
  await chrome.storage.local.set({ mediaxToken: token });
  setMsg("ok", token ? "Token saved." : "Token cleared.");
  if (token) {
    tokenDetailsEl.open = false;
    await refreshQueue();
  }
});

sendBtnEl.addEventListener("click", () =>
  enqueueUrl(urlInputEl.value, currentMode, qualitySelectEl.value)
);
urlInputEl.addEventListener("keydown", (e) => {
  if (e.key === "Enter") enqueueUrl(urlInputEl.value, currentMode, qualitySelectEl.value);
});

openAppBtnEl.addEventListener("click", async () => {
  const token = await getToken();
  if (!token) {
    tokenDetailsEl.open = true;
    return;
  }
  fetch(`${BRIDGE_URL}/api/show`, {
    method: "POST",
    headers: { "X-MediaX-Token": token },
  }).catch(() => {});
});

window.addEventListener("unload", () => {
  if (pollTimer) clearInterval(pollTimer);
});

init();
