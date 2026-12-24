import { openAddress, settle } from "./navigation.js";
import { callPage } from "./page.js";

const handlers = {
  "page.snapshot": (params) => callPage("snapshot", params),
  "page.scroll": (params) => callPage("scroll", params),
  "page.back": (params) => callPage("back", params),
  "page.settle": settle,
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
