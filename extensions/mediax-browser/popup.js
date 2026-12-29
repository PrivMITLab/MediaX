const BRIDGE_URL = "http://127.0.0.1:41923";

const dotEl = document.getElementById("dot");
const statusTextEl = document.getElementById("statusText");
const tokenInputEl = document.getElementById("tokenInput");
const saveBtnEl = document.getElementById("saveBtn");
const sendBtnEl = document.getElementById("sendBtn");
const msgEl = document.getElementById("msg");

function setStatus(ok, text) {
  dotEl.className = `dot ${ok ? "ok" : "err"}`;
  statusTextEl.textContent = text;
}

async function checkHealth() {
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

async function init() {
  const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
  if (mediaxToken) tokenInputEl.value = mediaxToken;
  await checkHealth();
}

saveBtnEl.addEventListener("click", async () => {
  const token = tokenInputEl.value.trim();
  await chrome.storage.local.set({ mediaxToken: token });
  msgEl.textContent = token ? "Token saved." : "Token cleared.";
});

sendBtnEl.addEventListener("click", async () => {
  msgEl.textContent = "Sending…";
  try {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (!tab || !tab.url) {
      msgEl.textContent = "No active tab URL found.";
      return;
    }
    const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
    if (!mediaxToken) {
      msgEl.textContent = "Paste your MediaX token below first.";
      return;
    }
    const resp = await fetch(`${BRIDGE_URL}/api/download`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        "X-MediaX-Token": mediaxToken.trim(),
      },
      body: JSON.stringify({ url: tab.url }),
    });
    if (!resp.ok) {
      const err = await resp.json().catch(() => ({}));
      msgEl.textContent = err.error || `Error HTTP ${resp.status}`;
      return;
    }
    msgEl.textContent = "Queued in MediaX!";
  } catch {
    msgEl.textContent = "MediaX is not running on 127.0.0.1:41923.";
  }
});

init();
