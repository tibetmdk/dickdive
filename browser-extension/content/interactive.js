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
    for (const element of root.querySelectorAll("*")) {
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

  Object.assign(globalThis.dickdive, { INTERACTIVE, interactiveElements, deepElementFromPoint });
})();
