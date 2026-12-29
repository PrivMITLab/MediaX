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
const urlInputEl = document.getElementById("urlInput");
const qualitySelectEl = document.getElementById("qualitySelect");
const sendBtnEl = document.getElementById("sendBtn");
const msgEl = document.getElementById("msg");
const queueListEl = document.getElementById("queueList");
const queueCountEl = document.getElementById("queueCount");
const tokenDetailsEl = document.getElementById("tokenDetails");
const tokenInputEl = document.getElementById("tokenInput");
const toggleTokenBtnEl = document.getElementById("toggleTokenBtn");
const saveBtnEl = document.getElementById("saveBtn");
const pillEls = Array.from(document.querySelectorAll(".pill[data-mode]"));

let currentMode = "video";
let pollTimer = null;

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
  } catch {
    // Silent while offline.
  }
}

async function enqueueCurrent() {
  const url = (urlInputEl.value || "").trim();
  if (!url) {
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
      body: JSON.stringify({
        url,
        mode: currentMode,
        quality: qualitySelectEl.value,
      }),
    });
    if (!resp.ok) {
      const err = await resp.json().catch(() => ({}));
      setMsg("err", err.error || `Error HTTP ${resp.status}`);
      return;
    }
    setMsg("ok", currentMode === "image" ? "Saving image in MediaX!" : "Queued in MediaX!");
    await refreshQueue();
  } catch {
    setStatus(false, "Offline");
    setMsg("err", "MediaX is not running on 127.0.0.1:41923.");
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
      urlInputEl.value = tab.url;
    }
  } catch {}

  const ok = await checkHealth();
  if (ok) {
    await refreshQueue();
  }
  pollTimer = window.setInterval(refreshQueue, 1500);
}

for (const el of pillEls) {
  el.addEventListener("click", () => setMode(el.dataset.mode));
}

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

sendBtnEl.addEventListener("click", enqueueCurrent);
urlInputEl.addEventListener("keydown", (e) => {
  if (e.key === "Enter") enqueueCurrent();
});

window.addEventListener("unload", () => {
  if (pollTimer) clearInterval(pollTimer);
});

init();
