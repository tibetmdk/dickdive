(() => {
  const refs = new WeakMap();
  const elements = new Map();
  let nextRef = 1;

  // Numbers start over on every page, so each page also gets a name of its own.
  const pageId = Math.random().toString(36).slice(2);

  /** Gives the element a number that stays the same for as long as it exists. */
  function refOf(element) {
    let ref = refs.get(element);
    if (!ref) {
      ref = nextRef++;
      refs.set(element, ref);
      elements.set(ref, new WeakRef(element));
    }
    return ref;
  }

  function elementOf(ref, page) {
    if (page !== pageId) throw new Error("sayfa bu arada değişti");
    const element = elements.get(ref)?.deref();
    if (!element?.isConnected) {
      elements.delete(ref);
      throw new Error("öğe artık sayfada değil");
    }
    return element;
  }

  Object.assign(globalThis.dickdive, { pageId, refOf, elementOf });
})();
