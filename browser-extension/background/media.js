import { activeTab, callTab } from "./page.js";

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

async function candidates() {
  const audible = await chrome.tabs.query({ audible: true });
  const latest = latestTab && (await chrome.tabs.get(latestTab).catch(() => null));
  const front = await activeTab().catch(() => null);
  return [...audible, latest, front].filter(Boolean);
}
