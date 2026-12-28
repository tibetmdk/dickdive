import { activeTab, callPage } from "./page.js";

const BLANK_PAGES = ["about:blank", "brave://newtab/", "chrome://newtab/"];
// Endings under which unrelated sites live, as in example.com.tr.
const SHARED_ENDINGS = new Set(["com.tr", "gov.tr", "edu.tr", "org.tr", "co.uk", "github.io"]);
const NAVIGATION_START_MS = 80;
const RETRY_MS = 60;
const SETTLE_LIMIT_MS = 8000;
// Not every page has a title of its own.
const TITLE_LIMIT_MS = 1500;
// Pages the extension may not enter, such as error pages, never answer.
const MAX_FAILURES = 5;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Where the person was when the assistant opened a tab, so it can go back.
const cameFrom = new Map();
chrome.tabs.onRemoved.addListener((id) => cameFrom.delete(id));

/**
 * Opens an address. Another site gets a tab of its own, so that the person does
 * not lose the page they were on.
 */
export async function openAddress({ url }) {
  const tab = await activeTab().catch(() => null);
  if (tab && (BLANK_PAGES.includes(tab.url) || isSameSite(tab.url, url))) {
    await chrome.tabs.update(tab.id, { url });
    return;
  }
  const opened = await chrome.tabs.create({ url });
  if (tab) cameFrom.set(opened.id, tab.id);
}

/** Goes to the previous page, or to the tab this one was opened from. */
export async function goBack() {
  const tab = await activeTab();
  // Error pages cannot be asked; the tab before them still can be shown.
  const { moved } = await callPage("back", {}).catch(() => ({ moved: false }));
  if (moved) return;
  const previous = cameFrom.get(tab.id);
  if (!previous) throw new Error("geri gidilecek sayfa yok");
  await chrome.tabs.update(previous, { active: true });
}

/** Whether two addresses share a site, such as tr. and en.wikipedia.org. */
function isSameSite(first, second) {
  const site = (url) => new URL(url).hostname.split(".").slice(-2).join(".");
  return site(first) === site(second) && !SHARED_ENDINGS.has(site(first));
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

/** The page in front, or the one that is on its way there. */
export async function whereabouts() {
  const tab = await activeTab();
  return { address: tab.pendingUrl || tab.url, title: tab.title };
}

/**
 * Waits until the page is there, if it is another one than before. Sites that
 * change their address without loading again go on showing the old page for a
 * while, and are quiet meanwhile. Their title tells when that is over.
 */
export async function arrive(left) {
  const { address } = await whereabouts();
  if (address === left.address) return { moved: false };
  if (withoutPart(address) !== withoutPart(left.address)) {
    const deadline = Date.now() + TITLE_LIMIT_MS;
    while (Date.now() < deadline && (await whereabouts()).title === left.title) await sleep(RETRY_MS);
  }
  await settle();
  return { moved: true };
}

/** The address without the part of the page that it points to. */
function withoutPart(address) {
  return address.split("#")[0];
}
