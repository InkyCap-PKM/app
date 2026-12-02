// Which view the Templates pane shows: scaffolds, Typst templates or Typst
// packages.
//
// The signal lives here rather than inside TemplatesPanel so other parts of the
// UI can send the user straight to a view (e.g. the Properties pane's link to
// the Typst packages). Opening the pane itself is App's job, so
// `openTemplatesView` sets the view and fires the event App listens for.

import { createSignal } from "solid-js";

export type TemplatesView = "scaffolds" | "templates" | "packages";

const [templatesView, setTemplatesView] = createSignal<TemplatesView>("scaffolds");

export { templatesView, setTemplatesView };

/** Reveal the Templates pane in the left sidebar, showing `view`. */
export function openTemplatesView(view: TemplatesView): void {
  setTemplatesView(view);
  document.dispatchEvent(new CustomEvent("inkycap:open-templates"));
}
