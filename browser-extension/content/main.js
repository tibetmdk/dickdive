(() => {
  const { snapshot, click } = globalThis.dickdive;
  const actions = { snapshot, click };

  chrome.runtime.onMessage.addListener(({ action, params }, _sender, reply) => {
    try {
      reply({ result: actions[action](params) });
    } catch (error) {
      reply({ error: error.message });
    }
  });
})();
