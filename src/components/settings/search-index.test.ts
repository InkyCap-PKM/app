/// <reference types="node" />
// Guards the Settings search index: every labelled setting on a settings tab
// must be searchable, and every indexed key must exist in en.json.
import { describe, it, expect, vi } from "vitest";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

vi.mock("../../stores/updater", () => ({ updatesManaged: () => false }));
vi.mock("../../lib/platform", () => ({ isLinux: () => true }));

import { SETTINGS_SEARCH_INDEX, searchSettings, revealCandidates } from "./search-index";

const ROOT = process.cwd();
const SETTINGS_DIR = join(ROOT, "src/components/settings");
const en: Record<string, string> = JSON.parse(
  readFileSync(join(ROOT, "src/locales/en.json"), "utf8"),
);
const translate = (key: string) => en[key] ?? key;

/** Source files whose labelled rows appear in the Settings tabs. */
const SCANNED_FILES = [
  ...readdirSync(SETTINGS_DIR)
    .filter((f) => f.endsWith(".tsx") && !f.includes(".test."))
    .map((f) => join(SETTINGS_DIR, f)),
  join(ROOT, "src/components/AttachmentFolderField.tsx"),
];

/** Labels found by the scan that are deliberately left out of the index. */
const NOT_SEARCHABLE = new Set([
  // Fields repeated on each external tool's card; the Extensions tab name is
  // what search finds.
  "settings.extensions.name",
  "settings.extensions.command",
  "settings.extensions.args",
  "settings.extensions.input",
  "settings.extensions.output",
  "settings.extensions.showIn",
  "settings.extensions.stripMarkup",
  // Shown only during a Markdown import, inside the import panel.
  "settings.export.sourceDialect",
]);

/** Locale keys used as a setting's label (`label={t("…")}`, but not a help
 *  button's accessible name) or as the text of a `.settings__label` element. */
function labelKeysIn(source: string): string[] {
  const patterns = [
    /(?<![-\w]|<HelpButton\s+)label=\{(?:t|trans)\("([^"]+)"\)\}/g,
    /class="settings__label"[^>]*>\s*\{(?:t|trans)\("([^"]+)"\)\}/g,
  ];
  return patterns.flatMap((re) => Array.from(source.matchAll(re), (m) => m[1]));
}

describe("settings search index", () => {
  const indexed = new Set(SETTINGS_SEARCH_INDEX.map((e) => e.labelKey));

  it("lists every labelled setting on the settings tabs", () => {
    const missing: string[] = [];
    for (const file of SCANNED_FILES) {
      for (const key of labelKeysIn(readFileSync(file, "utf8"))) {
        if (!indexed.has(key) && !NOT_SEARCHABLE.has(key)) missing.push(`${key} (${file})`);
      }
    }
    expect(missing, "add these to search-index.ts or NOT_SEARCHABLE").toEqual([]);
  });

  it("uses only keys that exist in en.json", () => {
    const keys = SETTINGS_SEARCH_INDEX.flatMap((e) =>
      e.descriptionKey ? [e.labelKey, e.descriptionKey] : [e.labelKey],
    );
    expect(keys.filter((k) => !(k in en))).toEqual([]);
  });

  it("searches only text that needs no filled-in values", () => {
    const keys = SETTINGS_SEARCH_INDEX.flatMap((e) =>
      e.descriptionKey ? [e.labelKey, e.descriptionKey] : [e.labelKey],
    );
    expect(keys.filter((k) => /\{\w+\}/.test(en[k] ?? ""))).toEqual([]);
  });

  it("indexes each label once", () => {
    expect(indexed.size).toBe(SETTINGS_SEARCH_INDEX.length);
  });
});

describe("searchSettings", () => {
  it("returns nothing for a blank query", () => {
    expect(searchSettings("  ", translate)).toEqual([]);
  });

  it("groups matches by tab and marks the matched words", () => {
    const groups = searchSettings("typewriter", translate);
    expect(groups.map((g) => g.tab)).toEqual(["editor"]);
    const [hit] = groups[0].hits;
    expect(hit.entry.labelKey).toBe("settings.editor.typewriter.label");
    expect(hit.ranges.length).toBeGreaterThan(0);
  });

  it("finds a setting by a word in its description", () => {
    const hits = searchSettings("Hunspell", translate).flatMap((g) => g.hits);
    expect(hits.map((h) => h.entry.labelKey)).toContain("settings.spellcheck.label");
  });

  it("requires every word of the query", () => {
    const one = searchSettings("tabs", translate).flatMap((g) => g.hits).length;
    const two = searchSettings("today tabs", translate).flatMap((g) => g.hits).length;
    expect(two).toBeGreaterThan(0);
    expect(two).toBeLessThan(one);
  });

  it("lists a tab whose name matches even when none of its settings do", () => {
    const groups = searchSettings(translate("settings.tab.extensions"), translate);
    expect(groups.find((g) => g.tab === "extensions")?.hits).toEqual([]);
  });
});

describe("revealCandidates", () => {
  it("falls back to the settings above, nearest first", () => {
    const entry = SETTINGS_SEARCH_INDEX.find(
      (e) => e.labelKey === "settings.editor.maxLineLength.label",
    )!;
    expect(revealCandidates(entry, translate)).toEqual([
      translate("settings.editor.maxLineLength.label"),
      translate("settings.editor.readableLineLength.label"),
    ]);
  });
});
