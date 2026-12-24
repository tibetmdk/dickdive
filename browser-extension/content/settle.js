(() => {
  const QUIET_MS = 300;
  // A page with next to nothing on it is probably still fetching its content.
  const SPARSE_QUIET_MS = 900;
  const SPARSE_COUNT = 8;
  const LIMIT_MS = 2500;

  function quietTime() {
    const isSparse = document.querySelectorAll("a[href], button").length < SPARSE_COUNT;
    return isSparse ? SPARSE_QUIET_MS : QUIET_MS;
  }

  /** Resolves once the page has loaded and stopped changing for a moment. */
  function settle() {
    return new Promise((resolve) => {
      let quietTimer;
      const finish = () => {
        observer.disconnect();
        downloads.disconnect();
        clearTimeout(quietTimer);
        clearTimeout(limitTimer);
        document.removeEventListener("readystatechange", restart);
        resolve({});
      };
      const restart = () => {
        clearTimeout(quietTimer);
        if (document.readyState !== "loading") quietTimer = setTimeout(finish, quietTime());
      };
      const observer = new MutationObserver(restart);
      const downloads = new PerformanceObserver(restart);
      const limitTimer = setTimeout(finish, LIMIT_MS);
      observer.observe(document, { childList: true, subtree: true });
      if (quietTime() === SPARSE_QUIET_MS) downloads.observe({ type: "resource" });
      document.addEventListener("readystatechange", restart);
      restart();
    });
  }

  Object.assign(globalThis.dickdive, { settle });
})();
