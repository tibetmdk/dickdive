// Finds words on the page, wherever they are, and brings them into view.
(() => {
  const { fold, interactiveElements, isRendered, nameOf, rectOf } = globalThis.dickdive;

  const MOST = 4;
  const MOST_BUTTONS = 25;
  const LONGEST = 220;
  const SKIPPED = "script, style, noscript, template, svg, head";

  const isInline = (node) =>
    node.nodeType === Node.TEXT_NODE || (node.nodeType === Node.ELEMENT_NODE && getComputedStyle(node).display === "inline");

  /**
   * Every stretch of text that reads as one, such as a paragraph or a label.
   * What `isSkipped` says of an element goes for everything in it.
   */
  function* passages(isSkipped = () => false) {
    const { SHOW_TEXT, SHOW_ELEMENT, FILTER_ACCEPT, FILTER_REJECT, FILTER_SKIP } = NodeFilter;
    const walker = document.createTreeWalker(document.body, SHOW_TEXT | SHOW_ELEMENT, (node) => {
      if (node.nodeType === Node.TEXT_NODE) return FILTER_ACCEPT;
      return isSkipped(node) ? FILTER_REJECT : FILTER_SKIP;
    });
    const seen = new Set();
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      if (!node.data.trim() || seen.has(node)) continue;
      const parent = node.parentElement;
      if (!parent || parent.closest(SKIPPED) || !parent.checkVisibility({ visibilityProperty: true })) continue;
      // Words in bold or in a link belong to the text around them.
      let first = node;
      while (first.parentNode !== document.body && isInline(first.parentNode)) first = first.parentNode;
      while (first.previousSibling && isInline(first.previousSibling)) first = first.previousSibling;
      const nodes = [];
      for (let part = first; part && isInline(part); part = part.nextSibling) nodes.push(...textsIn(part));
      nodes.forEach((it) => seen.add(it));
      const text = nodes.map((it) => it.data).join("").replace(/\s+/g, " ").trim();
      if (text) yield { nodes, text };
    }
  }

  function textsIn(node) {
    if (node.nodeType === Node.TEXT_NODE) return [node];
    return [...node.childNodes].flatMap(textsIn);
  }

  /** Long texts are cut around the first of the words. */
  function excerpt(text, words) {
    if (text.length <= LONGEST) return text;
    const at = Math.min(...words.map((word) => fold(text).indexOf(word)).filter((place) => place >= 0));
    const start = Math.max(0, at - LONGEST / 3);
    return `${start ? "…" : ""}${text.slice(start, start + LONGEST).trim()}…`;
  }

  /** The place of a passage, or rather of the part of it with the words. */
  function rangeOf({ nodes }, words) {
    const range = document.createRange();
    const node = nodes.find((it) => words.some((word) => fold(it.data).includes(word))) ?? nodes[0];
    range.selectNodeContents(node);
    return range;
  }

  /** What can be operated anywhere on the page. It may be called something else. */
  function buttons() {
    const names = [...interactiveElements(document)].filter(isRendered).map((it) => nameOf(it).slice(0, 30));
    return [...new Set(names.filter((name) => /[\p{L}\p{N}]/u.test(name)))].slice(0, MOST_BUTTONS);
  }

  /** The name of a field is no text on the page, and neither is the title of a button. */
  function named(words) {
    if (!words.length) return null;
    const isMeant = (element) => isRendered(element) && words.every((word) => fold(nameOf(element)).includes(word));
    const element = [...interactiveElements(document)].find(isMeant);
    if (!element) return null;
    element.scrollIntoView({ block: "center", behavior: "instant" });
    return { found: [nameOf(element)], complete: true, area: rectOf(element) };
  }

  /** Goes to the passage with the most of the words, and returns the best few. */
  function find({ words: wanted }) {
    const words = fold(wanted).split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    const matches = [];
    for (const passage of words.length ? passages() : []) {
      const folded = fold(passage.text);
      const count = words.filter((word) => folded.includes(word)).length;
      if (count) matches.push({ ...passage, count });
    }
    const most = Math.max(0, ...matches.map(({ count }) => count));
    const field = most < words.length && named(words);
    if (field) return field;
    if (!most) return { found: [], buttons: buttons() };
    // Among equals the shorter says it more to the point.
    const best = matches.filter(({ count }) => count === most).sort((a, b) => a.text.length - b.text.length).slice(0, MOST);
    const range = rangeOf(best[0], words);
    range.startContainer.parentElement.scrollIntoView({ block: "center", behavior: "instant" });
    const { x, y, width, height } = range.getBoundingClientRect();
    return { found: best.map(({ text }) => excerpt(text, words)), complete: most === words.length, area: { x, y, width, height } };
  }

  Object.assign(globalThis.dickdive, { find, passages });
})();
