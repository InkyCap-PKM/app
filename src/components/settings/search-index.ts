// What the Settings search box can find: each tab's settings and section
// headings, named by their locale keys so search works in every language.
//
// Keep each tab's entries in the order they appear on screen. When a result's
// row is hidden (it only shows once another setting is turned on), clicking it
// scrolls to the nearest entry above it that is showing, which is normally the
// setting that reveals it.
//
// `search-index.test.ts` fails when a settings tab gains a labelled row that
// isn't listed here.

import { isLinux } from "../../lib/platform";
import { updatesManaged } from "../../stores/updater";
import { foldForSearch, searchTerms, termRanges, type TextRange } from "../../lib/text-search";
import { TABS, type SettingsTab } from "./tabs";

export interface SettingsSearchEntry {
  tab: SettingsTab;
  /** Locale key of the text shown as the row's label or the heading. */
  labelKey: string;
  /** Locale key of the row's description or help text, also searched. */
  descriptionKey?: string;
  /** False where the setting is never shown, such as on another platform. */
  available?: () => boolean;
}

type Entry = Omit<SettingsSearchEntry, "tab">;

/** A row with a label and a description, where the keys share a prefix. */
const row = (prefix: string, extra: Partial<Entry> = {}): Entry => ({
  labelKey: `${prefix}.label`,
  descriptionKey: `${prefix}.description`,
  ...extra,
});

/** A section heading, or a row with no description. */
const heading = (labelKey: string, descriptionKey?: string, extra: Partial<Entry> = {}): Entry => ({
  labelKey,
  descriptionKey,
  ...extra,
});

const BY_TAB: Record<SettingsTab, Entry[]> = {
  overview: [
    heading("settings.overview.help"),
    heading("settings.overview.documentation", "settings.overview.documentationHint"),
    heading("settings.notebox.management"),
  ],
  editor: [
    row("settings.editor.readableLineLength"),
    row("settings.editor.maxLineLength"),
    row("settings.editor.autoPairBrackets"),
    row("settings.editor.autoPairTypst"),
    row("settings.editor.autoExpandMarkup"),
    row("settings.editor.smartIndentLists"),
    row("settings.editor.enterLineBreak"),
    row("settings.editor.editingMode"),
    row("settings.editor.typewriter"),
    row("settings.editor.focusMode"),
    row("settings.editor.focusDim"),
    heading("settings.editor.convenience"),
    row("settings.editor.selectionToolbar"),
    row("settings.editor.commandPalette"),
  ],
  language: [
    row("settings.language.ui"),
    row("settings.language.typesetting"),
    row("settings.spellcheck"),
    heading("settings.spellcheck.dictionaries", "settings.spellcheck.dictionariesHint"),
    heading("settings.spellcheck.install"),
    heading("settings.spellcheck.personal", "settings.spellcheck.personalHint"),
  ],
  appearance: [
    heading("settings.appearance.heading"),
    row("settings.appearance.theme"),
    row("settings.appearance.bgLight"),
    row("settings.appearance.bgDark"),
    row("settings.appearance.accent"),
    row("settings.appearance.colourblind"),
    row("settings.appearance.font.interface"),
    row("settings.appearance.font.editor"),
    row("settings.appearance.editorFontSize"),
    row("settings.appearance.font.mono"),
    row("settings.appearance.font.verse"),
    row("settings.appearance.uiScale"),
    row("settings.appearance.zoomTarget"),
    row("settings.appearance.folderGrouping"),
    row("settings.appearance.dateFormat"),
    heading("settings.rendering.heading"),
    row("settings.rendering.readingFormat"),
    row("settings.rendering.showWikilinks"),
    row("settings.rendering.showTags"),
    row("settings.appearance.font.text"),
    row("settings.rendering.textSize"),
    row("settings.rendering.pageSize"),
  ],
  files: [
    row("settings.files.newNoteLocation"),
    row("settings.files.newNoteFolder"),
    row("attachmentFolder"),
    row("settings.files.autoUpdateLinks"),
    row("settings.files.confirmDelete"),
    row("settings.files.showExtensions"),
    heading("settings.files.zettelkasten"),
    row("settings.files.zettelkastenEnabled"),
    row("settings.files.zidPattern"),
    row("settings.files.autoTitleZid"),
    heading("settings.files.maintenance"),
    row("settings.files.rebuildCache"),
  ],
  citations: [
    row("settings.citations.source"),
    row("settings.citations.bibFile"),
    row("settings.citations.zoteroPath"),
    row("settings.citations.style"),
    row("settings.citations.customCsl"),
  ],
  export: [
    heading("settings.export.heading"),
    heading("settings.export.importTypst", "settings.export.autoAddImport"),
    heading("settings.export.importMarkdown", "settings.export.importMarkdownDescription"),
    heading("settings.export.heading2"),
    heading("settings.export.pandocPath", "settings.export.pandocDescription"),
    heading("backup.section.title"),
    row("backup.enabled"),
    row("backup.destination"),
    row("backup.interval"),
    row("backup.keepCount"),
    row("backup.onlyOnChange"),
    row("backup.includeUserConfig"),
    // Its description carries the file-name tokens, so only the label is searched.
    heading("backup.filenamePattern.label"),
    row("backup.password"),
    heading("backup.lastBackup.label"),
  ],
  "creation-rules": [heading("creationRules.heading", "settings.creationRules.intro")],
  behaviour: [
    row("settings.behaviour.startup"),
    heading("settings.behaviour.startup.ruleLabel", "settings.behaviour.startup.ruleDescription"),
    heading("settings.behaviour.startup.target"),
    heading("settings.behaviour.tabs"),
    row("settings.behaviour.switchToNewTab"),
    row("settings.behaviour.newTabRecent"),
    row("settings.behaviour.newTabToday"),
    row("settings.behaviour.newTabUnwritten"),
    row("settings.behaviour.newTabListLength"),
    heading("settings.behaviour.rightPanel"),
    row("settings.behaviour.onThisDate"),
    heading("settings.behaviour.graphics", undefined, { available: isLinux }),
    row("settings.behaviour.gpuCompositing", { available: isLinux }),
    heading("settings.updates.title", undefined, { available: () => !updatesManaged() }),
    row("settings.updates.checkOnStartup", { available: () => !updatesManaged() }),
    row("settings.updates.includeBeta", { available: () => !updatesManaged() }),
    heading("settings.behaviour.journalScroll", "settings.behaviour.journalScroll.intro"),
    row("settings.behaviour.journalScroll.sortBy"),
    row("settings.behaviour.journalScroll.anchorScope"),
    row("settings.behaviour.journalScroll.customScope"),
  ],
  extensions: [],
  sources: [
    heading("settings.sources.heading"),
    heading("settings.sources.techniques.heading"),
    heading("settings.sources.notices.heading"),
  ],
};

/** Every searchable entry, tab by tab in sidebar order. */
export const SETTINGS_SEARCH_INDEX: readonly SettingsSearchEntry[] = TABS.flatMap((tab) =>
  BY_TAB[tab.id].map((entry) => ({ ...entry, tab: tab.id })),
);

/** One matching setting, with its label translated and the matched words
 *  marked. */
export interface SettingsSearchHit {
  entry: SettingsSearchEntry;
  label: string;
  ranges: TextRange[];
}

/** A tab in the search results: shown when its name or any of its settings
 *  matches. */
export interface SettingsSearchGroup {
  tab: SettingsTab;
  label: string;
  ranges: TextRange[];
  hits: SettingsSearchHit[];
}

/**
 * The tabs and settings matching `query`, in sidebar order. Every word of the
 * query must appear in a setting's label or description; case and accents are
 * ignored. `translate` turns a locale key into the shown text.
 */
export function searchSettings(
  query: string,
  translate: (key: string) => string,
): SettingsSearchGroup[] {
  const terms = searchTerms(query);
  if (terms.length === 0) return [];

  const groups: SettingsSearchGroup[] = [];
  for (const tab of TABS) {
    const tabLabel = translate(tab.labelKey);
    const tabFolded = foldForSearch(tabLabel);
    const hits: SettingsSearchHit[] = [];
    for (const entry of SETTINGS_SEARCH_INDEX) {
      if (entry.tab !== tab.id || entry.available?.() === false) continue;
      const label = translate(entry.labelKey);
      const text = foldForSearch(
        entry.descriptionKey ? `${label}\n${translate(entry.descriptionKey)}` : label,
      );
      if (terms.every((term) => text.includes(term))) {
        hits.push({ entry, label, ranges: termRanges(label, terms) });
      }
    }
    if (hits.length > 0 || terms.every((term) => tabFolded.includes(term))) {
      groups.push({ tab: tab.id, label: tabLabel, ranges: termRanges(tabLabel, terms), hits });
    }
  }
  return groups;
}

/**
 * The labels to look for on screen when revealing `entry`: its own, then those
 * of the entries above it in the same tab, nearest first, for when its row is
 * hidden until another setting is turned on.
 */
export function revealCandidates(
  entry: SettingsSearchEntry,
  translate: (key: string) => string,
): string[] {
  const tabEntries = SETTINGS_SEARCH_INDEX.filter(
    (e) => e.tab === entry.tab && e.available?.() !== false,
  );
  const at = tabEntries.indexOf(entry);
  return tabEntries
    .slice(0, at + 1)
    .reverse()
    .map((e) => translate(e.labelKey));
}
