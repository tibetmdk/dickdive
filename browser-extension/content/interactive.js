(() => {
  const ROLES = ["button", "link", "checkbox", "radio", "switch", "tab", "menuitem", "option", "combobox", "textbox", "slider"];

  /** Matches everything a person can operate. */
  const INTERACTIVE = [
    "a[href]",
    "button",
    "input:not([type=hidden])",
    "select",
    "textarea",
    "summary",
    "[contenteditable=true]",
    "[onclick]",
    ...ROLES.map((role) => `[role=${role}]`),
  ].join(",");

  /** Yields operable elements, including those inside open shadow roots. */
  function* interactiveElements(root) {
    const all = root.querySelectorAll("*");
    // Asking the browser for them is much faster than looking at every element.
    if (![...all].some((element) => element.shadowRoot)) return yield* root.querySelectorAll(INTERACTIVE);
    for (const element of all) {
      if (element.matches(INTERACTIVE)) yield element;
      if (element.shadowRoot) yield* interactiveElements(element.shadowRoot);
    }
  }

  function deepElementFromPoint({ x, y }) {
    let element = document.elementFromPoint(x, y);
    while (element?.shadowRoot) {
      const inner = element.shadowRoot.elementFromPoint(x, y);
      if (!inner || inner === element) break;
      element = inner;
    }
    return element;
  }

  /** Whether a click in the middle would really get there. */
  function isOnTop(element, { x, y, width, height }) {
    const hit = deepElementFromPoint({ x: x + width / 2, y: y + height / 2 });
    return hit && (element.contains(hit) || hit.closest(INTERACTIVE) === element);
  }

  Object.assign(globalThis.dickdive, { INTERACTIVE, interactiveElements, deepElementFromPoint, isOnTop });
})();
