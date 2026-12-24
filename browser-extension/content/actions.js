(() => {
  const { elementOf, rectOf, isInViewport, visibleCenter } = globalThis.dickdive;

  function deepElementFromPoint({ x, y }) {
    let element = document.elementFromPoint(x, y);
    while (element?.shadowRoot) {
      const inner = element.shadowRoot.elementFromPoint(x, y);
      if (!inner || inner === element) break;
      element = inner;
    }
    return element;
  }

  function isRelated(a, b) {
    return a.contains(b) || b.contains(a);
  }

  function assertReachable(element, point) {
    const hit = deepElementFromPoint(point);
    const isLabel = hit?.closest("label")?.control === element;
    if (hit && !isRelated(element, hit) && !isLabel) {
      throw new Error("öğenin üstünü başka bir şey örtüyor");
    }
  }

  function press(element, { x, y }) {
    const init = { bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, view: window };
    const pointer = { ...init, pointerId: 1, pointerType: "mouse", isPrimary: true };
    element.dispatchEvent(new PointerEvent("pointerdown", { ...pointer, buttons: 1 }));
    element.dispatchEvent(new MouseEvent("mousedown", { ...init, buttons: 1 }));
    element.focus({ preventScroll: true });
    element.dispatchEvent(new PointerEvent("pointerup", pointer));
    element.dispatchEvent(new MouseEvent("mouseup", init));
    element.click();
  }

  function click({ ref, page }) {
    const element = elementOf(ref, page);
    if (element.disabled) throw new Error("öğe devre dışı");
    if (!isInViewport(rectOf(element))) {
      element.scrollIntoView({ block: "center", behavior: "instant" });
    }
    const point = visibleCenter(rectOf(element));
    assertReachable(element, point);
    press(element, point);
  }

  Object.assign(globalThis.dickdive, { click });
})();
