import { beforeEach, describe, expect, it, vi } from "vitest";

// Whether the active tab is in a Journal Scroll, set by each test.
let scrollOn = false;
vi.mock("./journal-scroll", () => ({ isEnabled: () => scrollOn }));

import { closeAllTabs, getActiveTab, openTab, tabs } from "./tabs";
import { openTemplatesFile } from "./templates-panel";

const NOTE = "/nb/Reading notes.typ";
const SCAFFOLD = "/nb/.inkycap/scaffolds/daily.typ";

describe("openTemplatesFile", () => {
  beforeEach(() => {
    closeAllTabs();
    openTab({ type: "file", title: "Reading notes.typ", path: NOTE });
  });

  it("opens the file in the active tab, as opening a note does", () => {
    scrollOn = false;
    openTemplatesFile(SCAFFOLD, "daily.typ");
    expect(tabs.map((t) => t.path)).toEqual([SCAFFOLD]);
  });

  it("opens the file in a new tab when the active tab is a Journal Scroll", () => {
    scrollOn = true;
    openTemplatesFile(SCAFFOLD, "daily.typ");
    expect(tabs.map((t) => t.path)).toEqual([NOTE, SCAFFOLD]);
    expect(getActiveTab()?.path).toBe(SCAFFOLD);
  });
});
