// Tells apart buttons that all have the same name, like those in the rows of a
// list: by what else is written in their row.
(() => {
  const { nameOf } = globalThis.dickdive;

  const LONGEST = 100;
  /** What fills more of the window than this is no row any more. */
  const TALLEST = 0.5;
  const HAS_WORDS = /[\p{L}\p{N}]/u;

  /** The words in something, without the signs on its buttons. */
  function wordsIn(element) {
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    const words = [];
    let length = 0;
    for (let node = walker.nextNode(); node && length < LONGEST; node = walker.nextNode()) {
      const text = node.data.replace(/\s+/g, " ").trim();
      if (!HAS_WORDS.test(text) || node.parentElement?.closest("script, style")) continue;
      words.push(text);
      length += text.length + 1;
    }
    return words.join(" ").slice(0, LONGEST).trim();
  }

  const hasPeers = ({ tagName, parentElement }) =>
    [...parentElement.children].filter((other) => other.tagName === tagName).length > 1;

  /** The text of the row, card or bar around something, or nothing. */
  function rowOf(element) {
    const name = nameOf(element);
    for (let node = element; node.parentElement && node !== document.body; node = node.parentElement) {
      if (node.getBoundingClientRect().height > innerHeight * TALLEST) return "";
      if (!hasPeers(node)) continue;
      const words = wordsIn(node);
      if (words && words !== name) return words;
    }
    return "";
  }

  Object.assign(globalThis.dickdive, { rowOf });
})();
