import { keepFresh } from "./freshness.js";
import { connect } from "./native-port.js";
import { handleRequest } from "./router.js";

connect(handleRequest);
keepFresh();

// Registering these listeners makes Brave start the worker, and so the
// connection, as soon as the browser opens.
chrome.runtime.onStartup.addListener(() => {});
chrome.runtime.onInstalled.addListener(() => {});
