// Fills in a field that is known by its name.
(() => {
  const { chooseFrom, interactiveElements, isCalled, isInViewport, isOnTop, isRendered, nameOf, rectOf, replaceText } =
    globalThis.dickdive;

  const FIELDS = "input:not([type=checkbox], [type=radio], [type=button], [type=submit], [type=reset], [type=range], [type=file]), textarea, select";
  const SECRET = "[type=password], [autocomplete^=cc-]";

  const fields = () => [...interactiveElements(document)].filter((it) => it.matches(FIELDS) && isRendered(it));

  function fieldOf(what) {
    const named = fields().filter((it) => isCalled(it, what));
    if (named.length === 1) return named[0];
    if (named.length) throw new Error(`“${what}” adında birden çok alan var, type_text ile yerini vererek yaz`);
    const names = fields().map((it) => nameOf(it)).filter(Boolean);
    throw new Error(`“${what}” adında bir alan yok. Alanlar: ${names.slice(0, 15).join(", ") || "yok"}`);
  }

  /** Brings the field into view and tells where it is. */
  function findField({ what }) {
    const field = fieldOf(what);
    const canBeSeen = () => isInViewport(rectOf(field)) && isOnTop(field, rectOf(field));
    if (!canBeSeen()) field.scrollIntoView({ block: "center", behavior: "instant" });
    return { area: rectOf(field) };
  }

  function fillIn({ what, text }) {
    const field = fieldOf(what);
    if (field.matches(SECRET)) throw new Error("burası şifre ya da kart alanı, kişi kendisi yazmalı");
    if (field.disabled || field.readOnly) throw new Error(`“${what}” alanına yazılamıyor`);
    if (field.tagName === "SELECT") return { text: chooseFrom(field, text) };
    replaceText(field, text);
    return { text: field.value };
  }

  Object.assign(globalThis.dickdive, { findField, fillIn });
})();
