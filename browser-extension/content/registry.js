(() => {
  // The scripts can be loaded twice into one page: by the browser, and by us
  // when the page was slow to answer. Both copies have to share the numbers.
  const state = (globalThis.dickdive.state ??= {
    // Numbers start over on every page, so each page also has a name of its own.
    pageId: Math.random().toString(36).slice(2),
    refs: new WeakMap(),
    elements: new Map(),
    nextRef: 1,
  });

  /** An error that only means the page has moved on since it was read. */
  function stale(message) {
    return Object.assign(new Error(message), { stale: true });
  }

  /** Gives the element a number that stays the same for as long as it exists. */
  function refOf(element) {
    let ref = state.refs.get(element);
    if (!ref) {
      ref = state.nextRef++;
      state.refs.set(element, ref);
      state.elements.set(ref, new WeakRef(element));
    }
    return ref;
  }

  function assertPage(page) {
    if (page !== state.pageId) throw stale("sayfa bu arada değişti");
  }

  function elementOf(ref, page) {
    assertPage(page);
    const element = state.elements.get(ref)?.deref();
    if (!element?.isConnected) {
      state.elements.delete(ref);
      throw stale("öğe artık sayfada değil");
    }
    return element;
  }

  Object.assign(globalThis.dickdive, { pageId: state.pageId, refOf, elementOf, assertPage });
})();
