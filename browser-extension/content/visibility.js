(() => {
  function rectOf(element) {
    const { x, y, width, height } = element.getBoundingClientRect();
    return { x, y, width, height };
  }

  function hasSize({ width, height }) {
    return width > 1 && height > 1;
  }

  function isInViewport({ x, y, width, height }) {
    const reaches = x < innerWidth && y < innerHeight && x + width > 0 && y + height > 0;
    return reaches && hasSize({ width, height });
  }

  function isRendered(element) {
    return element.checkVisibility({ visibilityProperty: true });
  }

  /** Whether the element is there but cannot be seen, like the controls of a
   *  video while the pointer is elsewhere. */
  function isTransparent(element) {
    // Styled checkboxes are transparent, with a picture of a checkbox behind them.
    if (element.type === "checkbox" || element.type === "radio") return false;
    return !element.checkVisibility({ opacityProperty: true });
  }

  /** The middle of the part of the element that is on screen. */
  function visibleCenter({ x, y, width, height }) {
    const left = Math.max(x, 0);
    const top = Math.max(y, 0);
    const right = Math.min(x + width, innerWidth);
    const bottom = Math.min(y + height, innerHeight);
    return { x: (left + right) / 2, y: (top + bottom) / 2 };
  }

  Object.assign(globalThis.dickdive, { rectOf, hasSize, isInViewport, isRendered, isTransparent, visibleCenter });
})();
