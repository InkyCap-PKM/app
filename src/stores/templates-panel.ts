// Which view the Templates pane shows (scaffolds, Typst templates or Typst
// packages), and opening the files it lists.
//
// The signal lives here rather than inside TemplatesPanel so other parts of the
// UI can send the user straight to a view (e.g. the Properties pane's link to
// the Typst packages). Opening the pane itself is App's job, so
// `openTemplatesView` sets the view and fires the event App listens for.

import { createSignal } from "solid-js";
import { isEnabled as isScrollEnabled } from "./journal-scroll";
import { getActiveTab, openTab } from "./tabs";

export type TemplatesView = "scaffolds" | "templates" | "packages";

const [templatesView, setTemplatesView] = createSignal<TemplatesView>("scaffolds");

export { templatesView, setTemplatesView };

/** Reveal the Templates pane in the left sidebar, showing `view`. */
export function openTemplatesView(view: TemplatesView): void {
  setTemplatesView(view);
  document.dispatchEvent(new CustomEvent("inkycap:open-templates"));
}

/** Open a scaffold, or a file of an installed template or package, for
 *  editing. It replaces the active tab's file, as opening a note does, except
 *  in a Journal Scroll: there it gets a new tab, so the scroll and the place
 *  in it are kept. */
export function openTemplatesFile(path: string, title: string): void {
  const active = getActiveTab();
  const inScroll = !!active && isScrollEnabled(active.id);
  openTab({ type: "file", title, path }, { forceNewTab: inScroll });
}
