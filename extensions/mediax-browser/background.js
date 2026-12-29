const BRIDGE_URL = "http://127.0.0.1:41923";
const MENU_ID = "mediax-send-download";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({
      id: MENU_ID,
      title: "Download with MediaX",
      contexts: ["link", "video", "audio", "image", "page"],
    });
  });
});

async function sendToMediaX(url) {
  const { mediaxToken } = await chrome.storage.local.get("mediaxToken");
  if (!mediaxToken || typeof mediaxToken !== "string" || !mediaxToken.trim()) {
    throw new Error("Open the MediaX extension popup and paste your token first.");
  }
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
    throw new Error(err.error || `HTTP ${resp.status}`);
  }
  return true;
}

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID) return;
  const target = info.linkUrl || info.srcUrl || info.pageUrl || (tab && tab.url);
  if (!target) return;
  try {
    await sendToMediaX(target);
  } catch (e) {
    console.warn("[MediaX Bridge]", e.message || e);
  }
});
