const BRIDGE_URL = "http://127.0.0.1:41923";

const dotEl = document.getElementById("dot");
const statusTextEl = document.getElementById("statusText");
const refreshBtnEl = document.getElementById("refreshBtn");
const tokenInputEl = document.getElementById("tokenInput");
const toggleTokenBtnEl = document.getElementById("toggleTokenBtn");
const saveBtnEl = document.getElementById("saveBtn");
const sendBtnEl = document.getElementById("sendBtn");
const urlInputEl = document.getElementById("urlInput");
const sendUrlBtnEl = document.getElementById("sendUrlBtn");
const msgEl = document.getElementById("msg");

function setStatus(ok, text) {
  dotEl.className = `dot ${ok ? "ok" : "err"}`;
  statusTextEl.textContent = text;
}

function setMsg(kind, text) {
  msgEl.className = kind || "";
  msgEl.textContent = text;
}

async function checkHealth() {
  setStatus(false, "Checking…");
  try {
    const resp = await fetch(`${BRIDGE_URL}/api/health`);
    if (resp.ok) {
      setStatus(true, "Connected");
    } else {
      setStatus(false, "Offline");
    }
  } catch {
    setStatus(false, "Offline");
  }
}

async function enqueueUrl(rawUrl) {
  const url = (rawUrl || "").trim();
  if (!url) {
    setMsg("err", "Enter or select a valid http(s) URL.");
    return;
  }
  const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
  if (!mediaxToken || !mediaxToken.trim()) {
    setMsg("err", "Paste your MediaX token below first.");
    return;
  }
  setMsg("", "Sending…");
  try {
    const resp = await fetch(`${BRIDGE_URL}/api/download`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-MediaX-Token": mediaxToken.trim(),
      },
      body: JSON.stringify({ url }),
    });
    if (!resp.ok) {
      const err = await resp.json().catch(() => ({}));
      setMsg("err", err.error || `Error HTTP ${resp.status}`);
      return;
    }
    setMsg("ok", "Queued in MediaX!");
    urlInputEl.value = "";
  } catch {
    setStatus(false, "Offline");
    setMsg("err", "MediaX is not running on 127.0.0.1:41923.");
  }
}

async function init() {
  const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
  if (mediaxToken) tokenInputEl.value = mediaxToken;
  await checkHealth();
}

refreshBtnEl.addEventListener("click", checkHealth);

toggleTokenBtnEl.addEventListener("click", () => {
  const hidden = tokenInputEl.type === "password";
  tokenInputEl.type = hidden ? "text" : "password";
  toggleTokenBtnEl.textContent = hidden ? "Hide" : "Show";
});

saveBtnEl.addEventListener("click", async () => {
  const token = tokenInputEl.value.trim();
  await chrome.storage.local.set({ mediaxToken: token });
  setMsg("ok", token ? "Token saved." : "Token cleared.");
});

sendBtnEl.addEventListener("click", async () => {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || !tab.url) {
    setMsg("err", "No active tab URL found.");
    return;
  }
  await enqueueUrl(tab.url);
});

sendUrlBtnEl.addEventListener("click", () => enqueueUrl(urlInputEl.value));
urlInputEl.addEventListener("keydown", (e) => {
  if (e.key === "Enter") enqueueUrl(urlInputEl.value);
});

init();
