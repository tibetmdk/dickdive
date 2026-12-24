// Finds the first real result on a page of videos.
(() => {
  const ADVERTS = "ytd-ad-slot-renderer, ytd-promoted-video-renderer, [class*=promoted]";
  const TITLES = "a#video-title[href*='/watch'], ytd-video-renderer a[href*='/watch']";

  /** Whether this page shows the results of a search, and not of an earlier one. */
  function showsResultsOf(address) {
    const query = (url) => new URL(url).searchParams.get("search_query");
    return query(location.href) === query(address);
  }

  /** Opens the first video found, unless none has loaded yet. */
  function openFirstVideo({ results }) {
    if (!showsResultsOf(results)) return { found: false };
    const link = [...document.querySelectorAll(TITLES)].find((title) => !title.closest(ADVERTS));
    if (!link) return { found: false };
    // Going there directly also works while a cookie notice covers the page.
    location.assign(link.href);
    return { found: true };
  }

  Object.assign(globalThis.dickdive, { openFirstVideo });
})();
