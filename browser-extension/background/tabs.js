import { activeTab } from "./page.js";

const withTab = (work) => async () => {
  await work((await activeTab()).id);
};

export const newTab = async () => {
  await chrome.tabs.create({});
};
export const closeTab = withTab((id) => chrome.tabs.remove(id));
export const reload = withTab((id) => chrome.tabs.reload(id));
export const goForward = withTab((id) => chrome.tabs.goForward(id));

/** Moves to the tab on the right, or on the left, and around the end. */
export async function switchTab({ step }) {
  const tab = await activeTab();
  const tabs = await chrome.tabs.query({ windowId: tab.windowId });
  const next = tabs[(tab.index + step + tabs.length) % tabs.length];
  await chrome.tabs.update(next.id, { active: true });
}
