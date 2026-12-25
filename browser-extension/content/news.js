// Tells what has newly appeared on the page since it was last asked.
(() => {
  const { passages } = globalThis.dickdive;

  const LONGEST = 160;
  const HAS_WORDS = /[\p{L}\p{N}]/u;

  /** What could be read then. Nothing yet on a page that was just loaded. */
  let earlier = null;

  function isInView(node) {
    const range = document.createRange();
    range.selectNodeContents(node);
    const { width, height, top, bottom, left, right } = range.getBoundingClientRect();
    return width > 0 && height > 0 && bottom > 0 && right > 0 && top < innerHeight && left < innerWidth;
  }

  function inView() {
    const texts = new Set();
    for (const { nodes, text } of passages()) if (HAS_WORDS.test(text) && isInView(nodes[0])) texts.add(text);
    return texts;
  }

  function news() {
    const now = inView();
    const fresh = earlier ? [...now].filter((text) => !earlier.has(text)) : [document.title];
    earlier = now;
    const text = fresh.join(" | ");
    return { text: text.length > LONGEST ? `${text.slice(0, LONGEST).trim()}…` : text };
  }

  Object.assign(globalThis.dickdive, { news });
})();
