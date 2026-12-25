(() => {
  if (globalThis.dickdive.isListening) return;
  globalThis.dickdive.isListening = true;

  const { snapshot, reveal, click, type, scroll, scrollToEdge, back } = globalThis.dickdive;
  const { find, focused, inspect, nameAt, around, bring, choose, clickAt } = globalThis.dickdive;
  const { fillIn, findField, media, news, openFirstVideo, settle } = globalThis.dickdive;
  const actions = {
    snapshot, reveal, click, type, scroll, scrollToEdge, back, focused, inspect,
    find, nameAt, around, bring, choose, clickAt, fillIn, findField, media, news, openFirstVideo, settle,
  };

  async function run(action, params) {
    try {
      return { result: await actions[action](params) };
    } catch (error) {
      return { error: error.message, stale: error.stale };
    }
  }

  chrome.runtime.onMessage.addListener(({ action, params }, _sender, reply) => {
    run(action, params).then(reply);
    return true; // Keeps the channel open for the reply.
  });
})();
