import { activeTab, callPage, callTab } from "./page.js";

const RESULTS_LIMIT_MS = 8000;
const RESULTS_CHECK_MS = 100;

// Where something was last paused, so that it can go on from another tab.
let latestTab = null;

/**
 * Controls the music or video the person means: what is heard, wherever it
 * plays, or else what is on the page in front.
 */
export async function controlMedia({ command, percent, tab: name }) {
  for (const tab of name ? await tabsCalled(name) : await candidates()) {
    const state = await callTab(tab, "media", { command, percent }).catch(() => ({ found: false }));
    if (!state.found) continue;
    latestTab = tab.id;
    if (["unmute", "volume"].includes(command)) await giveVoice(tab.id);
    return { ...state, title: tab.title };
  }
  throw new Error("çalan bir şey bulamadım");
}

/** Tabs with this in their title or address, those that can be heard first. */
async function tabsCalled(name) {
  const wanted = name.trim().toLowerCase();
  const isCalled = ({ title, url }) => `${title} ${url}`.toLowerCase().includes(wanted);
  const tabs = (await chrome.tabs.query({})).filter(isCalled);
  if (!tabs.length) throw new Error(`“${name}” adında bir sekme yok`);
  return tabs.sort((a, b) => b.audible - a.audible);
}

/** The person may have silenced the whole tab themselves. */
async function giveVoice(id) {
  // Those silenced for now get their voice back anyway.
  if (!hushed.includes(id)) await setMuted([id], false);
}

// Tabs silenced while the person speaks.
let hushed = [];

/** Silences everything that plays, so that it does not drown out the person. */
export async function hush() {
  const tabs = await chrome.tabs.query({ audible: true, muted: false });
  hushed = [...hushed, ...tabs.map((tab) => tab.id)];
  await setMuted(hushed, true);
}

export async function unhush() {
  await setMuted(hushed, false);
  hushed = [];
}

// A tab may have been closed in the meantime.
const setMuted = (ids, muted) =>
  Promise.all(ids.map((id) => chrome.tabs.update(id, { muted }).catch(() => {})));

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
