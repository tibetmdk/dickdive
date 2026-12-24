(() => {
  const QUIET_MS = 300;
  const LIMIT_MS = 2500;

  /** Resolves once the page has loaded and stopped changing for a moment. */
  function settle() {
    return new Promise((resolve) => {
      let quietTimer;
      const finish = () => {
        observer.disconnect();
        clearTimeout(quietTimer);
        clearTimeout(limitTimer);
        document.removeEventListener("readystatechange", restart);
        resolve({});
      };
      const restart = () => {
        clearTimeout(quietTimer);
        if (document.readyState !== "loading") quietTimer = setTimeout(finish, QUIET_MS);
      };
      const observer = new MutationObserver(restart);
      const limitTimer = setTimeout(finish, LIMIT_MS);
      observer.observe(document, { childList: true, subtree: true });
      document.addEventListener("readystatechange", restart);
      restart();
    });
  }

  Object.assign(globalThis.dickdive, { settle });
})();
