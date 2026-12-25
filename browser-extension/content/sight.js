// Actions on a place in a screenshot, for things that are not in the list.
(() => {
  const { INTERACTIVE, deepElementFromPoint, describe, assertPage, pressAt, isField, rowOf } = globalThis.dickdive;

  /** Places are fractions of the visible page: 0 is left or top, 1 right or bottom. */
  function toPoint({ x, y }) {
    return { x: x * innerWidth, y: y * innerHeight };
  }

  /** Tells what is at a place, so that it can be judged before it is clicked. */
  function inspect({ page, ...place }) {
    assertPage(page);
    const point = toPoint(place);
    const element = deepElementFromPoint(point)?.closest(INTERACTIVE);
    const rect = { x: point.x - 1, y: point.y - 1, width: 2, height: 2 };
    return { rect, name: element ? describe(element).name : null };
  }

  /** The name of what is at a place, for a click made with the real mouse. */
  function nameAt(place) {
    const element = deepElementFromPoint(toPoint(place))?.closest(INTERACTIVE);
    if (!element) return { name: null };
    // A button without a name may do anything, but clicking into a field does nothing.
    return { name: describe(element).name || (isField(element) ? "yazı alanı" : ""), row: rowOf(element) };
  }

  function clickAt({ page, ...place }) {
    assertPage(page);
    const point = toPoint(place);
    const element = deepElementFromPoint(point);
    if (!element) throw new Error("orada tıklanacak bir şey yok");
    pressAt(element, point);
    return {};
  }

  Object.assign(globalThis.dickdive, { inspect, nameAt, clickAt });
})();
