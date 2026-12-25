// Chooses from a list that unfolds. The browser draws it outside of the page,
// where nobody can tell what is in it.
(() => {
  const { deepElementFromPoint, fold } = globalThis.dickdive;
  const MOST = 20;

  function listAt({ x, y }) {
    const element = deepElementFromPoint({ x: x * innerWidth, y: y * innerHeight });
    return element?.closest("select");
  }

  function best(options, text) {
    const wanted = fold(text).trim();
    const ranks = [(name) => name === wanted, (name) => name.startsWith(wanted), (name) => name.includes(wanted)];
    for (const fits of ranks) {
      const found = options.find((option) => fits(fold(option.text).trim()));
      if (found) return found;
    }
    return null;
  }

  /** Returns what was chosen. */
  function chooseFrom(list, text) {
    const options = [...list.options].filter((option) => !option.disabled);
    const option = best(options, text);
    if (!option) {
      const names = options.slice(0, MOST).map((it) => it.text.trim());
      throw new Error(`“${text}” bu listede yok. Seçenekler: ${names.join(", ")}`);
    }
    list.focus({ preventScroll: true });
    list.selectedIndex = option.index;
    for (const type of ["input", "change"]) list.dispatchEvent(new Event(type, { bubbles: true, composed: true }));
    return option.text.trim();
  }

  /** `open` means that the list has to be closed first. */
  function choose({ text, ...place }) {
    const list = listAt(place);
    if (!list || list.disabled) throw new Error("orada açılır liste yok");
    if (list.matches(":open")) return { chosen: "", open: true };
    return { chosen: chooseFrom(list, text), open: false };
  }

  Object.assign(globalThis.dickdive, { choose, chooseFrom });
})();
