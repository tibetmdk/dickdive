(() => {
  const { nameOf, roleOf, rectOf, hasSize, isInViewport, isRendered, refOf, pageId, isSearchField } = globalThis.dickdive;

  const MAX_TEXT_LENGTH = 12000;
  const MAX_OFFSCREEN = 150;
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
    if (isSearchField(element)) item.search = true;
    return item;
  }

  function readableText() {
    const root = document.querySelector("main, article, [role=main]") ?? document.body;
    return (root?.innerText ?? "").replace(/\s+/g, " ").trim().slice(0, MAX_TEXT_LENGTH);
  }

  /**
   * Lists what can be operated in the visible part of the page. A full reading
   * adds the rest of the page, after the visible part, and what the page says.
   */
  function snapshot({ full }) {
    const visible = [];
    const offscreen = [];
    for (const element of interactiveElements(document)) {
      const rect = rectOf(element);
      const isVisible = isInViewport(rect);
      const isWanted = isVisible || (full && offscreen.length < MAX_OFFSCREEN && hasSize(rect));
      if (!isWanted || !isRendered(element)) continue;
      if (isVisible) visible.push(describe(element, rect));
      else offscreen.push({ ...describe(element, rect), offscreen: true });
    }
    const page = { id: pageId, url: location.href, title: document.title };
    return { page, elements: [...visible, ...offscreen], text: full ? readableText() : "" };
  }

  Object.assign(globalThis.dickdive, { snapshot });
})();
