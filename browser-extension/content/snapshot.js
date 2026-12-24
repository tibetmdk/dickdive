(() => {
  const { nameOf, roleOf, rectOf, isInViewport, isRendered, refOf } = globalThis.dickdive;

  const INTERACTIVE = [
    "a[href]",
    "button",
    "input:not([type=hidden])",
    "select",
    "textarea",
    "summary",
    "[contenteditable=true]",
    "[onclick]",
    ...["button", "link", "checkbox", "radio", "switch", "tab", "menuitem", "option", "combobox", "textbox"].map(
      (role) => `[role=${role}]`,
    ),
  ].join(",");

  /** Yields matching elements, including those inside open shadow roots. */
  function* interactiveElements(root) {
    for (const element of root.querySelectorAll("*")) {
      if (element.matches(INTERACTIVE)) yield element;
      if (element.shadowRoot) yield* interactiveElements(element.shadowRoot);
    }
  }

  function describe(element, rect) {
    const item = { ref: refOf(element), role: roleOf(element), name: nameOf(element), rect };
    if (element.disabled) item.disabled = true;
    if (typeof element.value === "string" && item.role === "textbox" && element.type !== "password") {
      item.value = element.value;
    }
    return item;
  }

  function viewport() {
    return { innerHeight, outerHeight };
  }

  /** Lists what can be operated in the visible part of the page. */
  function snapshot() {
    const items = [];
    for (const element of interactiveElements(document)) {
      const rect = rectOf(element);
      if (isInViewport(rect) && isRendered(element)) items.push(describe(element, rect));
    }
    return { url: location.href, title: document.title, viewport: viewport(), elements: items };
  }

  Object.assign(globalThis.dickdive, { snapshot });
})();
