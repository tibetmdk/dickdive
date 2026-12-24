const HOST_NAME = "io.github.tibetmdk.dickdive";
const RECONNECT_DELAY_MS = 2000;

/** Keeps a native messaging connection open and answers every request on it. */
export function connect(handleRequest) {
  const port = chrome.runtime.connectNative(HOST_NAME);

  port.onMessage.addListener(async (request) => {
    port.postMessage(await answer(request, handleRequest));
  });

  port.onDisconnect.addListener(() => {
    console.warn("Host disconnected:", chrome.runtime.lastError?.message);
    setTimeout(() => connect(handleRequest), RECONNECT_DELAY_MS);
  });
}

async function answer({ id, method, params }, handleRequest) {
  try {
    return { id, result: (await handleRequest(method, params ?? {})) ?? null };
  } catch (error) {
    return { id, error: error.message, stale: error.stale };
  }
}
