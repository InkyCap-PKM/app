// The Settings sidebar while a search is typed: matching tabs, each followed
// by its matching settings. Clicking a tab opens it; clicking a setting opens
// its tab with that setting in view.
import { For, Show } from "solid-js";
import { useI18n } from "../../lib/i18n";
import HighlightedText from "../HighlightedText";
import type { SettingsSearchEntry, SettingsSearchGroup } from "./search-index";
import type { SettingsTab } from "./tabs";

export function SettingsSearchResults(props: {
  groups: SettingsSearchGroup[];
  /** The setting last opened from the results, shown as current. */
  activeEntry: SettingsSearchEntry | null;
  onPickTab: (tab: SettingsTab) => void;
  onPickEntry: (entry: SettingsSearchEntry) => void;
}) {
  const t = useI18n();
  return (
    <Show
      when={props.groups.length > 0}
      fallback={<p class="settings__search-empty">{t("settings.search.noResults")}</p>}
    >
      <For each={props.groups}>
        {(group) => (
          <>
            <button
              type="button"
              class="settings__tab settings__search-group"
              onClick={() => props.onPickTab(group.tab)}
            >
              <HighlightedText text={group.label} ranges={group.ranges} />
            </button>
            <For each={group.hits}>
              {(hit) => (
                <button
                  type="button"
                  class="settings__tab settings__search-hit"
                  classList={{ "settings__tab--active": props.activeEntry === hit.entry }}
                  onClick={() => props.onPickEntry(hit.entry)}
                >
                  <HighlightedText text={hit.label} ranges={hit.ranges} />
                </button>
              )}
            </For>
          </>
        )}
      </For>
    </Show>
  );
}
