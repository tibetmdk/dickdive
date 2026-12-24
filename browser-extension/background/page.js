const CONTENT_SCRIPTS = chrome.runtime.getManifest().content_scripts[0].js;

/** Runs an action in the active tab and returns its result. */
export async function callPage(action, params) {
  const tab = await activeTab();
  const reply = await send(tab.id, { action, params });
  if (reply.error) throw new Error(reply.error);
  return { ...reply.result, layout: await layoutOf(tab) };
}

/**
 * Size and scale of the page area. Asked from the browser, because Brave hides
 * the real sizes from pages to prevent fingerprinting.
 */
async function layoutOf(tab) {
  return { zoom: await chrome.tabs.getZoom(tab.id), height: tab.height };
}

async function activeTab() {
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  if (!tab) throw new Error("No active tab");
  return tab;
}

async function send(tabId, message) {
  try {
    return await chrome.tabs.sendMessage(tabId, message, { frameId: 0 });
  } catch {
    // Tabs opened before the extension was installed have no content script yet.
    await chrome.scripting.executeScript({ target: { tabId }, files: CONTENT_SCRIPTS });
    return chrome.tabs.sendMessage(tabId, message, { frameId: 0 });
  }
}
