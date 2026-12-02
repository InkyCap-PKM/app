// Settings dialog: owns the frame, tab list and each tab's reset action; each
// tab's content is in its own module under ./settings/. A setting added to a
// tab also gets an entry in ./settings/search-index.ts so search can find it.

import { Component, createEffect, createMemo, createSignal, Show, For } from "solid-js";
import { X } from "lucide-solid";
import { resetSettingGroups, resetNoteboxSettingGroups } from "../stores/settings";
import type { UserSettings, NoteboxSettings } from "../lib/types";
import { useI18n } from "../lib/i18n";
import CreationRuleEditor from "./CreationRuleEditor";
import { OverviewSection } from "./settings/OverviewSection";
import { LanguageSettingsSection } from "./settings/LanguageSettingsSection";
import { EditorSettingsSection } from "./settings/EditorSettingsSection";
import { AppearanceSettingsSection } from "./settings/AppearanceSettingsSection";
import { FileSettingsSection } from "./settings/FileSettingsSection";
import { CitationsSettingsSection } from "./settings/CitationsSettingsSection";
import { ExportSettingsSection } from "./settings/ExportSettingsSection";
import { BackupSettingsSection } from "./settings/BackupSettingsSection";
import { BehaviourSettingsSection } from "./settings/BehaviourSettingsSection";
import { ExtensionsSettingsSection } from "./settings/ExtensionsSettingsSection";
import { SourcesSettingsSection } from "./settings/SourcesSettingsSection";
import { SettingsSearchResults } from "./settings/SettingsSearchResults";
import { TABS, type SettingsTab } from "./settings/tabs";
import { searchSettings, revealCandidates, type SettingsSearchEntry } from "./settings/search-index";
import { revealSetting } from "./settings/reveal-setting";

interface SettingsPanelProps {
  visible: boolean;
  onClose: () => void;
  initialTab?: string;
}

/**
 * Which settings groups a tab's "Reset to defaults" resets. A tab can cover
 * user and notebox groups (e.g. Files resets the user file toggles and the
 * notebox's folder paths).
 */
type TabSettingGroups = {
  user: (keyof UserSettings)[];
  notebox: (keyof NoteboxSettings)[];
};

const TAB_SETTING_GROUPS: Record<SettingsTab, TabSettingGroups> = {
  overview: { user: [], notebox: [] },
  editor: { user: ["editor"], notebox: [] },
  // Spellcheck settings live in the `editor` group, but resetting from this tab
  // would wipe all editor settings — so it offers no per-tab reset (use Editor).
  language: { user: [], notebox: [] },
  appearance: { user: ["appearance", "document"], notebox: [] },
  files: { user: ["files"], notebox: ["files"] },
  citations: { user: ["citations"], notebox: ["citations"] },
  export: { user: ["export", "backup"], notebox: [] },
  "creation-rules": { user: [], notebox: [] },
  behaviour: {
    user: ["startup", "behaviour", "updates"],
    notebox: ["startup", "journal_scroll"],
  },
  extensions: { user: ["external_tools"], notebox: [] },
  // Sources is informational only — nothing to reset.
  sources: { user: [], notebox: [] },
};

function tabHasResettableGroups(tab: SettingsTab): boolean {
  const g = TAB_SETTING_GROUPS[tab];
  return g.user.length > 0 || g.notebox.length > 0;
}

function resetTabSettings(tab: SettingsTab) {
  const g = TAB_SETTING_GROUPS[tab];
  if (g.user.length > 0) resetSettingGroups(g.user);
  if (g.notebox.length > 0) resetNoteboxSettingGroups(g.notebox);
}

// The last settings tab viewed, at module level so it survives closing the
// dialog. Not saved, so it starts at "overview" after a restart. An
// `initialTab` prop (a deep link) wins.
const [activeTab, setActiveTab] = createSignal<SettingsTab>("overview");

const SettingsPanel: Component<SettingsPanelProps> = (props) => {
  const t = useI18n();

  createEffect(() => {
    if (props.visible && props.initialTab) {
      const tab = TABS.find((t) => t.id === props.initialTab);
      if (tab) setActiveTab(tab.id);
    }
  });

  // Settings search. The query starts empty each time the dialog opens.
  const [query, setQuery] = createSignal("");
  // The setting last opened from the results, marked as current there.
  const [searchEntry, setSearchEntry] = createSignal<SettingsSearchEntry | null>(null);
  const searching = () => query().trim() !== "";
  const searchGroups = createMemo(() => searchSettings(query(), t));
  let bodyRef: HTMLDivElement | undefined;

  createEffect(() => {
    if (!props.visible) {
      setQuery("");
      setSearchEntry(null);
    }
  });

  function openTab(tab: SettingsTab) {
    setSearchEntry(null);
    setActiveTab(tab);
    if (bodyRef) bodyRef.scrollTop = 0;
  }

  function openSearchEntry(entry: SettingsSearchEntry) {
    setSearchEntry(entry);
    setActiveTab(entry.tab);
    // Wait a frame so the tab's rows are laid out before scrolling to one.
    requestAnimationFrame(() => {
      if (bodyRef) revealSetting(bodyRef, revealCandidates(entry, t));
    });
  }

  function handleSearchKeyDown(e: KeyboardEvent) {
    if (e.key === "Escape" && query() !== "") {
      // Clear the search first; a second Escape closes the dialog.
      e.preventDefault();
      e.stopPropagation();
      setQuery("");
    } else if (e.key === "Enter") {
      const first = searchGroups()[0];
      if (!first) return;
      e.preventDefault();
      if (first.hits.length > 0) openSearchEntry(first.hits[0].entry);
      else openTab(first.tab);
    }
  }

  function handleOverlayClick(e: MouseEvent) {
    if ((e.target as HTMLElement).classList.contains("settings__overlay")) {
      props.onClose();
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      props.onClose();
    }
  }

  return (
    <Show when={props.visible}>
      <div
        class="settings__overlay"
        onClick={handleOverlayClick}
        onKeyDown={handleKeyDown}
        tabIndex={-1}
      >
        <div class="settings__panel">
          <div class="settings__header">
            <h2 class="settings__title">{t("settings.title")}</h2>
            <button
              class="ui-icon-btn ui-icon-btn--round"
              onClick={props.onClose}
              aria-label={t("common.close")}
              title={t("common.close")}
            >
              <X size={18} />
            </button>
          </div>

          <div class="settings__content">
            {/* Sidebar navigation */}
            <div class="settings__sidebar">
              <div class="left-sidebar__filter-wrap settings__search">
                <input
                  class="left-sidebar__filter-input"
                  type="text"
                  placeholder={t("settings.search.placeholder")}
                  aria-label={t("settings.search.label")}
                  value={query()}
                  onInput={(e) => setQuery(e.currentTarget.value)}
                  onKeyDown={handleSearchKeyDown}
                  // Focused on open so typing searches straight away.
                  ref={(el) => setTimeout(() => el.focus(), 0)}
                />
                <Show when={query().length > 0}>
                  <button
                    class="left-sidebar__filter-clear"
                    onMouseDown={(e) => { e.preventDefault(); setQuery(""); }}
                    title={t("references.clearFilter")}
                    aria-label={t("references.clearFilter")}
                  >
                    <X size={12} />
                  </button>
                </Show>
              </div>
              <div class="settings__tab-list" classList={{ "settings__tab-list--results": searching() }}>
                <Show
                  when={searching()}
                  fallback={
                    <For each={TABS}>
                      {(tab) => (
                        <button
                          class={`settings__tab ${activeTab() === tab.id ? "settings__tab--active" : ""}`}
                          onClick={() => openTab(tab.id)}
                        >
                          {t(tab.labelKey)}
                        </button>
                      )}
                    </For>
                  }
                >
                  <SettingsSearchResults
                    groups={searchGroups()}
                    activeEntry={searchEntry()}
                    onPickTab={openTab}
                    onPickEntry={openSearchEntry}
                  />
                </Show>
              </div>
            </div>

            {/* Main content area */}
            <div class="settings__main">
              <div class="settings__body" ref={bodyRef}>
                <Show when={activeTab() === "overview"}>
                  <OverviewSection onClose={props.onClose} />
                </Show>
                <Show when={activeTab() === "editor"}>
                  <EditorSettingsSection />
                </Show>
                <Show when={activeTab() === "language"}>
                  <LanguageSettingsSection />
                </Show>
                <Show when={activeTab() === "appearance"}>
                  <AppearanceSettingsSection />
                </Show>
                <Show when={activeTab() === "files"}>
                  <FileSettingsSection />
                </Show>
                <Show when={activeTab() === "citations"}>
                  <CitationsSettingsSection />
                </Show>
                <Show when={activeTab() === "export"}>
                  <ExportSettingsSection />
                  <BackupSettingsSection />
                </Show>
                <Show when={activeTab() === "creation-rules"}>
                  <div class="settings__section">
                    <p class="settings__section-note">
                      {t("settings.creationRules.intro")}
                    </p>
                  </div>
                  <CreationRuleEditor />
                </Show>
                <Show when={activeTab() === "behaviour"}>
                  <BehaviourSettingsSection />
                </Show>
                <Show when={activeTab() === "extensions"}>
                  <ExtensionsSettingsSection />
                </Show>
                <Show when={activeTab() === "sources"}>
                  <SourcesSettingsSection />
                </Show>
              </div>

              {/* Footer */}
              <div class="settings__footer">
                <Show when={tabHasResettableGroups(activeTab())}>
                  <button
                    class="btn btn--danger"
                    onClick={() => resetTabSettings(activeTab())}
                  >
                    {t("settings.resetToDefaults")}
                  </button>
                </Show>
              </div>
            </div>
          </div>
        </div>
      </div>
    </Show>
  );
};

export default SettingsPanel;
