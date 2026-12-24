import { activeTab } from "./page.js";

const FORMAT = { format: "jpeg", quality: 70 };

/** Takes a picture of the visible part of the page. */
export async function takeScreenshot() {
  const tab = await activeTab();
  if (await showsSecretFields(tab.id)) {
    throw new Error("sayfada şifre veya kart alanı var, görüntüsünü göndermiyorum");
  }
  const url = await chrome.tabs.captureVisibleTab(tab.windowId, FORMAT);
  return { jpeg: url.slice(url.indexOf(",") + 1) };
}

/** Looks in every frame, because sign-in and payment forms often have their own. */
async function showsSecretFields(tabId) {
  const results = await chrome.scripting.executeScript({
    target: { tabId, allFrames: true },
    func: () => {
      const fields = document.querySelectorAll("input[type=password], input[autocomplete^=cc-]");
      return [...fields].some((field) => field.checkVisibility());
    },
  });
  return results.some(({ result }) => result);
}
