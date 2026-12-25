// Tells what can be operated around a place, for aiming the real mouse.
(() => {
  const { INTERACTIVE, interactiveElements, deepElementFromPoint, nameOf } = globalThis.dickdive;
  const { fold, isRendered, hasSize, rowOf } = globalThis.dickdive;

  /** In pixels of the page. What is further away is not what was aimed at. */
  const REACH = 130;
  const MOST = 60;
  /** No name of a button is longer than this. */
  const LONGEST = 120;

  function distance({ x, y, width, height }, point) {
    return Math.hypot(
      Math.max(x - point.x, 0, point.x - x - width),
      Math.max(y - point.y, 0, point.y - y - height),
    );
  }

  /** A link over two lines has a hole in the middle, so its lines count one by one. */
  function areasOf(element) {
    return [...element.getClientRects()].filter(hasSize);
  }

  /** Whether a click in the middle would really get there. */
  function isOnTop(element, { x, y, width, height }) {
    const hit = deepElementFromPoint({ x: x + width / 2, y: y + height / 2 });
    return hit && (element.contains(hit) || hit.closest(INTERACTIVE) === element);
  }

  /** How far a slider is, from 0 to 1. Nothing for everything else. */
  function trackOf(element) {
    if (element.matches("input[type=range]")) {
      const [min, max] = [Number(element.min || 0), Number(element.max || 100)];
      // The knob does not reach the very ends.
      const inset = Math.min(element.offsetHeight, 16) / 2;
      return { value: (Number(element.value) - min) / (max - min || 1), inset };
    }
    if (element.getAttribute("role") !== "slider") return null;
    const read = (name, otherwise) => Number(element.getAttribute(name) ?? otherwise);
    const [min, max] = [read("aria-valuemin", 0), read("aria-valuemax", 100)];
    const value = (read("aria-valuenow", min) - min) / (max - min || 1);
    return { value: Number.isFinite(value) ? value : 0, inset: 0 };
  }

  const isInView = ({ x, y, width, height }) => x + width > 0 && y + height > 0 && x < innerWidth && y < innerHeight;

  /**
   * The place is given in fractions of the visible page. What is called exactly
   * `what` is told wherever it can be seen: the model may know the name better.
   * `hidden` means that it is only somewhere else on the page.
   */
  function around({ x, y, what }) {
    const point = { x: x * innerWidth, y: y * innerHeight };
    const wanted = fold(what ?? "").trim();
    const isWanted = (element) => {
      // Asking every link of a long page for its name would take too long.
      const texts = [element.textContent, element.title, element.getAttribute("aria-label") ?? ""];
      const mayBe = wanted && texts.some((text) => text.length < LONGEST && fold(text).includes(wanted));
      return mayBe && fold(nameOf(element)) === wanted;
    };
    let [isShown, isHidden] = [false, false];
    const targets = [];
    for (const element of interactiveElements(document)) {
      const seen = areasOf(element).filter(isInView);
      let near = seen.filter((area) => distance(area, point) <= REACH);
      if (!near.length && isWanted(element)) {
        near = seen;
        isHidden ||= !seen.length && isRendered(element);
      }
      if (!near.length || !isRendered(element)) continue;
      const area = near.sort((a, b) => distance(a, point) - distance(b, point))[0];
      if (!isOnTop(element, area)) continue;
      const { x, y, width, height } = area;
      targets.push({ element, area: { x, y, width, height } });
      isShown ||= wanted && fold(nameOf(element)) === wanted;
    }
    targets.sort((a, b) => distance(a.area, point) - distance(b.area, point));
    const about = ({ element, area }) => ({ name: nameOf(element), area, track: trackOf(element), row: rowOf(element) });
    return { targets: targets.slice(0, MOST).map(about), hidden: isHidden && !isShown };
  }

  Object.assign(globalThis.dickdive, { around });
})();
