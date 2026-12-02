// The Settings dialog's tabs, in sidebar order. Shared by the dialog and the
// settings search index.

export type SettingsTab =
  | "overview"
  | "editor"
  | "language"
  | "appearance"
  | "files"
  | "citations"
  | "export"
  | "creation-rules"
  | "behaviour"
  | "extensions"
  | "sources";

export const TABS: { id: SettingsTab; labelKey: string }[] = [
  { id: "overview", labelKey: "settings.tab.overview" },
  { id: "editor", labelKey: "settings.tab.editor" },
  // "Language" is the home for spellcheck today and any future language work
  // (UI translations, per-language typography, etc.).
  { id: "language", labelKey: "settings.tab.language" },
  { id: "appearance", labelKey: "settings.tab.appearance" },
  { id: "files", labelKey: "settings.tab.files" },
  { id: "citations", labelKey: "settings.tab.citations" },
  { id: "export", labelKey: "settings.tab.export" },
  { id: "creation-rules", labelKey: "settings.tab.creationRules" },
  { id: "behaviour", labelKey: "settings.tab.behaviour" },
  { id: "extensions", labelKey: "settings.tab.extensions" },
  // Acknowledgements for the open-source components InkyCap is built on — kept
  // last so it reads as a closing "thank you" rather than a configuration tab.
  { id: "sources", labelKey: "settings.tab.sources" },
];
