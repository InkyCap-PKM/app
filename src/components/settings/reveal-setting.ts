// Scrolls a setting found through the Settings search into view and briefly
// highlights it.

/** Class that highlights a revealed setting; styled in settings.css. */
const TARGET_CLASS = "settings__search-target";
/** How long the highlight stays, matching the fade in settings.css. */
const HIGHLIGHT_MS = 2000;

let highlighted: { el: HTMLElement; timer: number } | null = null;

/** The text written directly inside `el`, without that of child elements
 *  such as the "this notebox" badge. */
function ownText(el: Element): string {
  let text = "";
  for (const node of el.childNodes) {
    if (node.nodeType === Node.TEXT_NODE) text += node.textContent ?? "";
  }
  return text.trim();
}

/** The row or section heading holding the first `.settings__label` in
 *  `container` whose text is one of `labels`, trying them in order. */
function findSettingElement(container: HTMLElement, labels: readonly string[]): HTMLElement | null {
  const shown = Array.from(container.querySelectorAll<HTMLElement>(".settings__label"));
  for (const label of labels) {
    const match = shown.find((el) => ownText(el) === label);
    if (match) {
      return match.closest<HTMLElement>(".settings__row, .settings__section-header") ?? match;
    }
  }
  return null;
}

/**
 * Scroll the setting labelled with the first of `labels` found in `container`
 * into view and highlight it for a moment. Later labels are fallbacks for a
 * setting whose row isn't showing. Returns whether anything was found.
 */
export function revealSetting(container: HTMLElement, labels: readonly string[]): boolean {
  const target = findSettingElement(container, labels);
  if (!target) return false;

  if (highlighted) {
    window.clearTimeout(highlighted.timer);
    highlighted.el.classList.remove(TARGET_CLASS);
  }
  const reduceMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
  target.scrollIntoView({ block: "center", behavior: reduceMotion ? "auto" : "smooth" });
  target.classList.add(TARGET_CLASS);
  const el = target;
  highlighted = {
    el,
    timer: window.setTimeout(() => {
      el.classList.remove(TARGET_CLASS);
      if (highlighted?.el === el) highlighted = null;
    }, HIGHLIGHT_MS),
  };
  return true;
}
