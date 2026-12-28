// Brings something into view that is known by its name only.
(() => {
  const { interactiveElements, isCalled, isInViewport, isOnTop, isRendered, rectOf } = globalThis.dickdive;

  const canBeSeen = (element) => isInViewport(rectOf(element)) && isOnTop(element, rectOf(element));

  /** Only when there is a single one of that name. Nothing when it is there already. */
  function bring({ what }) {
    const named = [];
    for (const element of interactiveElements(document)) {
      if (!isCalled(element, what) || !isRendered(element)) continue;
      named.push(element);
      if (named.length > 1) return { area: null };
    }
    const [element] = named;
    if (!element || canBeSeen(element)) return { area: null };
    element.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });
    return { area: canBeSeen(element) ? rectOf(element) : null, scrolled: true, list: element.tagName === "SELECT" };
  }

  Object.assign(globalThis.dickdive, { bring });
})();
