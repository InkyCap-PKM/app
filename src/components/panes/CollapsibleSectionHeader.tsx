import { Component, Show } from "solid-js";
import { ChevronDown, ChevronRight } from "lucide-solid";

/**
 * A side-panel section heading that opens and closes the section below it,
 * with a chevron showing which. Clicking it, or Enter or Space while it has
 * focus, calls `onToggle`; the caller keeps the open state and shows or hides
 * the section's content.
 */
const CollapsibleSectionHeader: Component<{
  label: string;
  /** Shown in brackets after the label when above zero, so a closed section
   *  still says how much it holds. */
  count?: number;
  expanded: boolean;
  onToggle: () => void;
  /** Extra classes for spacing in a particular pane. */
  class?: string;
}> = (props) => (
  <div
    class={`right-panel__section-header right-panel__section-header--clickable${
      props.class ? ` ${props.class}` : ""
    }`}
    onClick={() => props.onToggle()}
    role="button"
    tabindex="0"
    onKeyDown={(e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        props.onToggle();
      }
    }}
    aria-expanded={props.expanded}
  >
    <span>
      {props.label}
      <Show when={props.count}>
        <span class="right-panel__count"> ({props.count})</span>
      </Show>
    </span>
    <div class="right-panel__header-actions">
      <Show
        when={props.expanded}
        fallback={<ChevronRight size={14} class="right-panel__section-chevron" />}
      >
        <ChevronDown size={14} class="right-panel__section-chevron" />
      </Show>
    </div>
  </div>
);

export default CollapsibleSectionHeader;
