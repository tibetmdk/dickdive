// Tells what has newly appeared on the page since it was last asked.
(() => {
  const { INTERACTIVE, isInViewport, isRendered, nameOf, passages, rectOf } = globalThis.dickdive;

  const LONGEST = 160;
  const MOST_BELOW = 8;
  const HAS_WORDS = /[\p{L}\p{N}]/u;

  /** What could be read then. Nothing yet on a page that was just loaded. */
  let earlier = null;
  /** What was out of view already. */
  const known = new WeakSet();

  function isInView(node) {
    const range = document.createRange();
    range.selectNodeContents(node);
    const { width, height, top, bottom, left, right } = range.getBoundingClientRect();
    return width > 0 && height > 0 && bottom > 0 && right > 0 && top < innerHeight && left < innerWidth;
  }

  /** Long pages are mostly out of view, and need not be read. What has no size may still show its insides. */
  function isElsewhere(element) {
    const { width, height, top, bottom } = element.getBoundingClientRect();
    return width > 0 && height > 0 && (bottom <= 0 || top >= innerHeight);
  }

  function inView() {
    const texts = new Set();
    for (const { nodes, text } of passages(isElsewhere)) if (HAS_WORDS.test(text) && isInView(nodes[0])) texts.add(text);
    return texts;
  }

  /** The names of what can be operated further down, as far as that is new. */
  function below() {
    const names = new Set();
    for (const element of document.querySelectorAll(INTERACTIVE)) {
      if (known.has(element) || !isRendered(element) || isInViewport(rectOf(element))) continue;
      known.add(element);
      if (names.size < MOST_BELOW && rectOf(element).y > 0) names.add(nameOf(element).slice(0, 30));
    }
    return [...names].filter((name) => HAS_WORDS.test(name));
  }

  function news() {
    const now = inView();
    const fresh = earlier ? [...now].filter((text) => !earlier.has(text)) : [document.title];
    earlier = now;
    const text = fresh.join(" | ");
    return { text: text.length > LONGEST ? `${text.slice(0, LONGEST).trim()}…` : text, below: below() };
  }

  Object.assign(globalThis.dickdive, { news });
})();
