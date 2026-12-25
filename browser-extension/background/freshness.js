const BACKGROUND = ["main", "native-port", "router", "page", "tabs", "media", "navigation", "screenshot", "freshness"];

/**
 * Brave keeps running the background part it once read, even after the files
 * have changed, while pages already get the new scripts. Loads the extension
 * again in that case, so that both parts know the same things.
 */
export async function keepFresh() {
  const { content_scripts: [{ js }] } = chrome.runtime.getManifest();
  const files = [...BACKGROUND.map((name) => `background/${name}.js`), ...js];
  const texts = await Promise.all(files.map(async (file) => (await fetch(chrome.runtime.getURL(file))).text()));
  const build = await digest(texts.join("\0"));
  const { build: known } = await chrome.storage.local.get("build");
  if (build === known) return;
  // Written down first, so that it is loaded again only once.
  await chrome.storage.local.set({ build });
  if (known) chrome.runtime.reload();
}

async function digest(text) {
  const bytes = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return [...new Uint8Array(bytes)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}
