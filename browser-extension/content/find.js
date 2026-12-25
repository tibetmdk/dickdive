// Finds words on the page, wherever they are, and brings them into view.
(() => {
  const MOST = 4;
  const LONGEST = 220;
  const SKIPPED = "script, style, noscript, template, svg, head";

  /** Letters without case and accents, so that "Çalışma" and "calisma" are the same. */
  function fold(text) {
    return text.toLocaleLowerCase("tr").replaceAll("ı", "i").normalize("NFD").replace(/\p{M}/gu, "");
  }

  /** The smallest parts of the page that hold a text of their own. */
  function* passages() {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const seen = new Set();
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.data.trim()) continue;
      const element = blockOf(node.parentElement);
      if (!element || seen.has(element)) continue;
      seen.add(element);
      if (element.closest(SKIPPED) || !element.checkVisibility({ visibilityProperty: true })) continue;
      const text = element.innerText.replace(/\s+/g, " ").trim();
      if (text) yield { element, text };
    }
  }

  /** Words in bold or in a link belong to the paragraph around them. */
  function blockOf(element) {
    while (element && getComputedStyle(element).display === "inline") element = element.parentElement;
    return element;
  }

  /** Long texts are cut around the first of the words. */
  function excerpt(text, words) {
    if (text.length <= LONGEST) return text;
    const at = Math.min(...words.map((word) => fold(text).indexOf(word)).filter((place) => place >= 0));
    const start = Math.max(0, at - LONGEST / 3);
    return `${start ? "…" : ""}${text.slice(start, start + LONGEST).trim()}…`;
  }

  /** Goes to the passage with the most of the words, and returns the best few. */
  function find({ words: wanted }) {
    const words = fold(wanted).split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    if (!words.length) return { found: [] };
    const matches = [];
    for (const { element, text } of passages()) {
      const folded = fold(text);
      const count = words.filter((word) => folded.includes(word)).length;
      if (count) matches.push({ element, text, count });
    }
    const most = Math.max(0, ...matches.map(({ count }) => count));
    // Among equals the shorter says it more to the point.
    const best = matches.filter(({ count }) => count === most).sort((a, b) => a.text.length - b.text.length).slice(0, MOST);
    best[0]?.element.scrollIntoView({ block: "center", behavior: "instant" });
    return { found: best.map(({ text }) => excerpt(text, words)), complete: most === words.length };
  }

  Object.assign(globalThis.dickdive, { find });
})();
