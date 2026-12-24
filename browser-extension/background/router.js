import { callPage } from "./page.js";

const handlers = {
  "page.snapshot": (params) => callPage("snapshot", params),
  "element.click": (params) => callPage("click", params),
};

export async function handleRequest(method, params) {
  const handler = handlers[method];
  if (!handler) throw new Error(`Unknown method: ${method}`);
  return handler(params);
}
