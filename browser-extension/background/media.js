import { activeTab, callPage, callTab } from "./page.js";

const RESULTS_LIMIT_MS = 8000;
const RESULTS_CHECK_MS = 100;

// Where something was last paused, so that it can go on from another tab.
let latestTab = null;

/**
 * Controls the music or video the person means: what is heard, wherever it
 * plays, or else what is on the page in front.
 */
export async function controlMedia({ command }) {
  for (const tab of await candidates()) {
    const { found } = await callTab(tab, "media", { command }).catch(() => ({ found: false }));
    if (!found) continue;
    latestTab = tab.id;
    return;
  }
  throw new Error("çalan bir şey bulamadım");
}

/** Opens the first video once the results of a search have loaded. */
export async function playFirst({ results }) {
  const deadline = Date.now() + RESULTS_LIMIT_MS;
  while (Date.now() < deadline) {
    const { found } = await callPage("openFirstVideo", { results }).catch(() => ({ found: false }));
    if (found) return;
    await new Promise((resolve) => setTimeout(resolve, RESULTS_CHECK_MS));
  }
  throw new Error("sonuçlar yüklenmedi");
}

async function candidates() {
  const audible = await chrome.tabs.query({ audible: true });
  const latest = latestTab && (await chrome.tabs.get(latestTab).catch(() => null));
  const front = await activeTab().catch(() => null);
  return [...audible, latest, front].filter(Boolean);
}
