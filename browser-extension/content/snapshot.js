(() => {
  const { nameOf, roleOf, rectOf, hasSize, isInViewport, isRendered, isTransparent } = globalThis.dickdive;
  const { refOf, pageId, isSearchField, interactiveElements } = globalThis.dickdive;

  const MAX_TEXT_LENGTH = 12000;
  const MAX_OFFSCREEN = 150;

  /** Whether clicking only unfolds a menu or a list to choose from. */
  function opensSomething(element) {
    const isDisguisedCheckbox = element.type === "checkbox" && element.getAttribute("role") === "button";
    return isDisguisedCheckbox || element.matches("[aria-haspopup]:not([aria-haspopup=false]), [aria-expanded], summary");
  }

  function describe(element) {
    const item = { ref: refOf(element), role: roleOf(element), name: nameOf(element), rect: rectOf(element) };
    if (element.disabled) item.disabled = true;
    if (isSearchField(element)) item.search = true;
    if (opensSomething(element)) item.opens = true;
    return item;
  }

  function readableText() {
    const root = document.querySelector("main, article, [role=main]") ?? document.body;
    return (root?.innerText ?? "").replace(/\s+/g, " ").trim().slice(0, MAX_TEXT_LENGTH);
  }

  /**
   * Lists what can be operated in the visible part of the page. A full reading
   * also has what the page says, controls that only show while the pointer is
   * over them, such as those of a video, and the rest of the page.
   */
  function snapshot({ full }) {
    const visible = [];
    const hidden = [];
    const offscreen = [];
    for (const element of interactiveElements(document)) {
      const rect = rectOf(element);
      if (!hasSize(rect) || !isRendered(element)) continue;
      const transparent = isTransparent(element);
      if (!isInViewport(rect)) {
        if (full && !transparent && offscreen.length < MAX_OFFSCREEN) offscreen.push({ ...describe(element), offscreen: true });
      } else if (!transparent) visible.push(describe(element));
      else if (full) hidden.push({ ...describe(element), hidden: true });
    }
    const page = { id: pageId, url: location.href, title: document.title };
    return { page, elements: [...visible, ...hidden, ...offscreen], text: full ? readableText() : "" };
  }

  Object.assign(globalThis.dickdive, { snapshot, describe });
})();
