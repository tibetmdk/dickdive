// Content scripts cannot be ES modules, so they share this namespace. It lives
// in the extension's isolated world and is invisible to the page.
globalThis.dickdive ??= {};

(() => {
  const MAX_NAME_LENGTH = 120;
  const HAS_WORDS = /[\p{L}\p{N}]/u;
  const BUTTON_INPUTS = new Set(["button", "submit", "reset"]);
  const ROLE_BY_TAG = {
    A: "link",
    BUTTON: "button",
    SELECT: "combobox",
    SUMMARY: "button",
    TEXTAREA: "textbox",
  };

  /** Letters without case and accents, so that "Çalışma" and "calisma" are the same. */
  function fold(text) {
    return text.toLocaleLowerCase("tr").replaceAll("ı", "i").normalize("NFD").replace(/\p{M}/gu, "");
  }

  function clean(text) {
    return (text ?? "").replace(/\s+/g, " ").trim().slice(0, MAX_NAME_LENGTH);
  }

  function labelledBy(element) {
    const ids = element.getAttribute("aria-labelledby")?.split(/\s+/) ?? [];
    return ids.map((id) => element.getRootNode().getElementById?.(id)?.textContent).join(" ");
  }

  function imageText(element) {
    return element.querySelector("img[alt]")?.alt || element.querySelector("svg title")?.textContent;
  }

  /** What the developers call it: better than nothing for a bare icon. */
  function iconHint(element) {
    const icon = element.querySelector("svg use")?.getAttribute("href")?.split("#")[1];
    const dataIcon = element.querySelector("[data-icon]")?.dataset.icon;
    const hint = icon || dataIcon || element.dataset.testid || element.id;
    return hint ? `simge: ${hint.replace(/[-_]+/g, " ")}` : "";
  }

  /** The text a person would use to refer to the element. */
  function nameOf(element) {
    const isButtonInput = element.tagName === "INPUT" && BUTTON_INPUTS.has(element.type);
    const isField = "labels" in element && element.tagName !== "BUTTON";
    const candidates = [
      labelledBy(element),
      element.getAttribute("aria-label"),
      isButtonInput && element.value,
      isField && element.labels?.[0]?.innerText,
      element.getAttribute("placeholder"),
      !isField && element.innerText,
      imageText(element),
      element.title,
      // Without a label people go by what it shows.
      element.tagName === "SELECT" && element.selectedOptions[0]?.text,
      element.name,
    ];
    const names = candidates.map((text) => clean(text || "")).filter(Boolean);
    const inWords = names.find((name) => HAS_WORDS.test(name));
    if (!inWords) return names[0] ?? (isField ? "" : iconHint(element));
    // The title of a button says more than the sign on it, but people see the sign.
    const sign = isField ? "" : clean(element.innerText);
    return sign && !HAS_WORDS.test(sign) ? `${inWords} ${sign}` : inWords;
  }

  /** Words that only say what kind of thing it is. "Listeye ekle" is a name, "Konu listesi" not all of it. */
  const KINDS = new Set(
    ("alan alani kutu kutusu dugme dugmesi buton butonu button simge simgesi ikon ikonu icon sekme sekmesi tab " +
      "link linki baglanti baglantisi menu menusu acilir listesi dropdown input field").split(" "),
  );
  function plain(text) {
    const words = fold(text).split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    const telling = words.filter((word) => !KINDS.has(word));
    return (telling.length ? telling : words).join(" ");
  }

  /** Whether this is exactly its name. Asking all of a long page for their names takes too long. */
  function isCalled(element, name) {
    const wanted = plain(name ?? "");
    const isField = "labels" in element && element.tagName !== "BUTTON";
    const texts = [isField ? nameOf(element) : element.textContent, element.title, element.getAttribute("aria-label") ?? ""];
    const mayBe = wanted && texts.some((text) => text.length <= MAX_NAME_LENGTH && plain(text).includes(wanted));
    return Boolean(mayBe) && plain(nameOf(element)) === wanted;
  }

  function roleOf(element) {
    const explicit = element.getAttribute("role");
    if (explicit) return explicit;
    if (element.tagName !== "INPUT") return ROLE_BY_TAG[element.tagName] ?? "generic";
    if (BUTTON_INPUTS.has(element.type)) return "button";
    if (element.type === "checkbox" || element.type === "radio") return element.type;
    return "textbox";
  }

  Object.assign(globalThis.dickdive, { fold, nameOf, isCalled, roleOf });
})();
