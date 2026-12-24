(() => {
  const refs = new WeakMap();
  const elements = new Map();
  let nextRef = 1;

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

  function elementOf(ref) {
    const element = elements.get(ref)?.deref();
    if (!element?.isConnected) {
      elements.delete(ref);
      throw new Error(`Element ${ref} is no longer on the page`);
    }
    return element;
  }

  Object.assign(globalThis.dickdive, { refOf, elementOf });
})();
