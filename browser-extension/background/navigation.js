import { activeTab, callPage } from "./page.js";

const BLANK_PAGES = ["about:blank", "brave://newtab/", "chrome://newtab/"];
const NAVIGATION_START_MS = 80;
const RETRY_MS = 60;
const SETTLE_LIMIT_MS = 8000;
// Pages the extension may not enter, such as error pages, never answer.
const MAX_FAILURES = 5;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Opens an address without replacing the page the person was on. */
export async function openAddress({ url }) {
  const tab = await activeTab().catch(() => null);
  if (tab && BLANK_PAGES.includes(tab.url)) await chrome.tabs.update(tab.id, { url });
  else await chrome.tabs.create({ url });
}

/**
 * Waits until the page can be used after an action. Does not wait for slow
 * pictures or adverts, only for the content to stop changing.
 */
export async function settle() {
  const deadline = Date.now() + SETTLE_LIMIT_MS;
  let failures = 0;
  await sleep(NAVIGATION_START_MS);
  while (Date.now() < deadline && failures < MAX_FAILURES) {
    const tab = await activeTab();
    const isLeaving = tab.pendingUrl && tab.pendingUrl !== tab.url;
    if (!isLeaving) {
      // Fails when the page is replaced while it is being watched.
      const settled = await callPage("settle", {}).catch(() => null);
      if (settled) return;
      if (tab.status === "complete") failures++;
    }
    await sleep(RETRY_MS);
  }
}
