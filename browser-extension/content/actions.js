(() => {
  const { elementOf, rectOf, isInViewport, visibleCenter } = globalThis.dickdive;

  const DIALOGS =
    "dialog, [role=dialog], [role=alertdialog], [aria-modal=true], tp-yt-paper-dialog, [class*=consent]";

  function deepElementFromPoint({ x, y }) {
    let element = document.elementFromPoint(x, y);
    while (element?.shadowRoot) {
      const inner = element.shadowRoot.elementFromPoint(x, y);
      if (!inner || inner === element) break;
      element = inner;
    }
    return element;
  }

  /**
   * Refuses to click behind a dialog. Other things in the way are ignored: sites
   * often lay decoration over their own buttons.
   */
  function assertReachable(element, point) {
    const dialog = deepElementFromPoint(point)?.closest(DIALOGS);
    if (!dialog || dialog.contains(element)) return;
    const text = (dialog.innerText ?? "").replace(/\s+/g, " ").trim().slice(0, 100);
    throw new Error(`öğenin üstünü bir pencere örtüyor: “${text}…”`);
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

  function bringIntoView(element) {
    if (isInViewport(rectOf(element))) return;
    element.scrollIntoView({ block: "center", behavior: "instant" });
  }

  /** Scrolls to an element and tells where on the page area it ended up. */
  function reveal({ ref, page }) {
    const element = elementOf(ref, page);
    bringIntoView(element);
    return { rect: rectOf(element) };
  }

  function canScroll(element) {
    const { overflowY } = getComputedStyle(element);
    return element.scrollHeight > element.clientHeight + 1 && /auto|scroll/.test(overflowY);
  }

  /** Scrolls whatever is in the middle of the screen by most of its height. */
  function scroll({ down }) {
    let target = deepElementFromPoint({ x: innerWidth / 2, y: innerHeight / 2 });
    while (target && !canScroll(target)) target = target.parentElement;
    target ??= document.scrollingElement;
    const before = target.scrollTop;
    const step = Math.min(target.clientHeight, innerHeight) * 0.85;
    target.scrollBy({ top: down ? step : -step, behavior: "instant" });
    if (target.scrollTop === before) throw new Error("sayfa bu yönde daha fazla kaymıyor");
    return {};
  }

  /**
   * Goes back from inside the page. The browser's own way back skips pages the
   * person never touched, and those the assistant left count as such.
   */
  function back() {
    if (history.length < 2) return { moved: false };
    setTimeout(() => history.back()); // After the reply is on its way.
    return { moved: true };
  }

  function click({ ref, page }) {
    const element = elementOf(ref, page);
    if (element.disabled) throw new Error("öğe devre dışı");
    bringIntoView(element);
    const point = visibleCenter(rectOf(element));
    assertReachable(element, point);
    press(element, point);
  }

  Object.assign(globalThis.dickdive, { reveal, click, scroll, back });
})();
