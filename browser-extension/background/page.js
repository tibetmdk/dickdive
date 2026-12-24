const CONTENT_SCRIPTS = chrome.runtime.getManifest().content_scripts[0].js;

/** Runs an action in the active tab and returns its result. */
export async function callPage(action, params) {
  return callTab(await activeTab(), action, params);
}

export async function callTab(tab, action, params) {
  const reply = await send(tab, { action, params });
  if (reply.error) throw Object.assign(new Error(reply.error), { stale: reply.stale });
  return { ...reply.result, layout: await layoutOf(tab) };
}

/**
 * Size and scale of the page area. Asked from the browser, because Brave hides
 * the real sizes from pages to prevent fingerprinting.
 */
async function layoutOf(tab) {
  return { zoom: await chrome.tabs.getZoom(tab.id), height: tab.height };
}

export async function activeTab() {
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  if (!tab) throw new Error("açık sekme yok");
  return tab;
}

async function send({ id: tabId }, message) {
  try {
    return await chrome.tabs.sendMessage(tabId, message, { frameId: 0 });
  } catch {
    // Tabs opened before the extension was installed have no content script yet.
    await injectInto(tabId);
    return chrome.tabs.sendMessage(tabId, message, { frameId: 0 });
  }
}

async function injectInto(tabId) {
  try {
    await chrome.scripting.executeScript({ target: { tabId }, files: CONTENT_SCRIPTS });
  } catch {
    throw new Error("Brave bu sayfaya erişmeye izin vermiyor");
  }
}
