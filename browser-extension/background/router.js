import { controlMedia, hush, playFirst, unhush } from "./media.js";
import { arrive, goBack, openAddress, settle, whereabouts } from "./navigation.js";
import { callPage } from "./page.js";
import { takeScreenshot } from "./screenshot.js";
import { closeTab, goForward, newTab, reload, switchTab } from "./tabs.js";

const handlers = {
  "page.snapshot": (params) => callPage("snapshot", params),
  "page.scroll": (params) => callPage("scroll", params),
  "page.edge": (params) => callPage("scrollToEdge", params),
  "page.back": goBack,
  "page.settle": settle,
  "page.whereabouts": whereabouts,
  "page.arrive": arrive,
  "page.screenshot": takeScreenshot,
  "page.find": (params) => callPage("find", params),
  "page.news": (params) => callPage("news", params),
  "page.focus": (params) => callPage("focused", params),
  "place.name": (params) => callPage("nameAt", params),
  "field.find": (params) => callPage("findField", params),
  "field.fill": (params) => callPage("fillIn", params),
  "place.choose": (params) => callPage("choose", params),
  "place.bring": (params) => callPage("bring", params),
  "place.around": (params) => callPage("around", params),
  "place.inspect": (params) => callPage("inspect", params),
  "place.click": (params) => callPage("clickAt", params),
  "element.reveal": (params) => callPage("reveal", params),
  "element.click": (params) => callPage("click", params),
  "element.type": (params) => callPage("type", params),
  "tabs.open": openAddress,
  "tabs.new": newTab,
  "tabs.close": closeTab,
  "tabs.reload": reload,
  "tabs.forward": goForward,
  "tabs.switch": switchTab,
  "media.control": controlMedia,
  "media.playFirst": playFirst,
  "media.hush": hush,
  "media.unhush": unhush,
};

export async function handleRequest(method, params) {
  const handler = handlers[method];
  if (!handler) throw new Error(`Unknown method: ${method}`);
  return handler(params);
}
