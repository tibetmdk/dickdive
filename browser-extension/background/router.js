import { goBack, openAddress, settle } from "./navigation.js";
import { callPage } from "./page.js";
import { takeScreenshot } from "./screenshot.js";

const handlers = {
  "page.snapshot": (params) => callPage("snapshot", params),
  "page.scroll": (params) => callPage("scroll", params),
  "page.back": goBack,
  "page.settle": settle,
  "page.screenshot": takeScreenshot,
  "place.inspect": (params) => callPage("inspect", params),
  "place.click": (params) => callPage("clickAt", params),
  "element.reveal": (params) => callPage("reveal", params),
  "element.click": (params) => callPage("click", params),
  "element.type": (params) => callPage("type", params),
  "tabs.open": openAddress,
};

export async function handleRequest(method, params) {
  const handler = handlers[method];
  if (!handler) throw new Error(`Unknown method: ${method}`);
  return handler(params);
}
