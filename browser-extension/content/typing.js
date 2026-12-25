(() => {
  const { elementOf, nameOf } = globalThis.dickdive;

  const SEARCH_WORDS = /(?<!\p{L})(ara|arama|arayın|search|query)(?!\p{L})/iu;

  /** Whether pressing Enter here only searches, rather than sending something. */
  function isSearchField(element) {
    const hints = [nameOf(element), element.name, element.id, element.getAttribute("placeholder")];
    return (
      element.type === "search" ||
      element.getAttribute("role") === "searchbox" ||
      Boolean(element.closest("[role=search]")) ||
      hints.some((hint) => SEARCH_WORDS.test(hint ?? ""))
    );
  }

  function replaceText(element, text) {
    element.focus({ preventScroll: true });
    if (element.isContentEditable) getSelection().selectAllChildren(element);
    else element.select();
    // Unlike setting the value, this behaves like typing, so sites notice it.
    document.execCommand("insertText", false, text);
    if (!element.isContentEditable && element.value !== text) setValue(element, text);
  }

  function setValue(element, text) {
    // Frameworks replace the setter on the element itself; use the original.
    const { set } = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(element), "value");
    set.call(element, text);
    element.dispatchEvent(new InputEvent("input", { bubbles: true, composed: true, data: text }));
    element.dispatchEvent(new Event("change", { bubbles: true }));
  }

  function pressEnter(element) {
    const init = { key: "Enter", code: "Enter", keyCode: 13, which: 13, bubbles: true, cancelable: true, composed: true };
    const goesOn = ["keydown", "keypress"].every((type) => element.dispatchEvent(new KeyboardEvent(type, init)));
    element.dispatchEvent(new KeyboardEvent("keyup", init));
    if (goesOn && element.form) element.form.requestSubmit();
  }

  function type({ ref, page, text, submit }) {
    const element = elementOf(ref, page);
    if (element.type === "password") throw new Error("şifre alanlarına yazmıyorum");
    if (element.disabled || element.readOnly) throw new Error("bu alana yazılamıyor");
    if (!element.isContentEditable && typeof element.select !== "function") {
      throw new Error("bu öğeye yazı yazılmaz");
    }
    replaceText(element, text);
    if (submit) pressEnter(element);
    return {};
  }

  /** Only what surely takes no text. Frames and unknown elements may well do. */
  const NO_FIELD =
    "html, body, a, button, summary, input:is([type=button], [type=submit], [type=reset], [type=checkbox], [type=radio], [type=range], [type=color], [type=file], [type=image])";

  const takesText = (element) => element.isContentEditable || !element.matches(NO_FIELD);
  /** Whether it is there to be written into, for sure. */
  const isField = (element) =>
    element.isContentEditable || (/^(INPUT|TEXTAREA)$/.test(element.tagName) && takesText(element));

  /** Whether a field where Enter may only begin a new line still has a text in it. */
  function stillHolds(element, text) {
    const isOneLine = !element.isContentEditable && element.tagName !== "TEXTAREA";
    if (!text || isOneLine) return false;
    const plain = (it) => it.replace(/\s+/g, " ").trim();
    return plain(element.isContentEditable ? element.innerText : element.value).includes(plain(text));
  }

  /**
   * What the keyboard goes to. Nothing on the page has it in the address bar.
   * `typed` is a text that may have been sent from there.
   */
  function focused({ typed } = {}) {
    let element = document.activeElement;
    while (element?.shadowRoot?.activeElement) element = element.shadowRoot.activeElement;
    if (!document.hasFocus() || !element) return { onPage: false };
    const isPassword = element.type === "password";
    return {
      onPage: true,
      search: isSearchField(element),
      password: isPassword,
      takesText: takesText(element),
      unsent: stillHolds(element, typed),
    };
  }

  Object.assign(globalThis.dickdive, { type, focused, isSearchField, isField, replaceText });
})();
