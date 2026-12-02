import { describe, it, expect } from "vitest";
import { searchTerms, termRanges, foldForSearch } from "./text-search";

describe("searchTerms", () => {
  it("splits on whitespace and folds case and accents", () => {
    expect(searchTerms("  Thème  CLAIR ")).toEqual(["theme", "clair"]);
  });

  it("is empty for a blank query", () => {
    expect(searchTerms("   ")).toEqual([]);
  });
});

describe("foldForSearch", () => {
  it("lets an unaccented query find accented text", () => {
    expect(foldForSearch("Éditeur par défaut")).toContain("editeur");
    expect(foldForSearch("Éditeur par défaut")).toContain("defaut");
  });
});

describe("termRanges", () => {
  it("marks every occurrence of every word in the original text", () => {
    expect(termRanges("Tab header and tabs", ["tab"])).toEqual([
      [0, 3],
      [15, 18],
    ]);
  });

  it("maps ranges back past accents and decomposed characters", () => {
    // "é" written as e + combining accent is two string positions.
    const text = "Thème défaut";
    const [first, second] = termRanges(text, ["theme", "defaut"]);
    expect(text.slice(...first)).toBe("Thème");
    expect(text.slice(...second)).toBe("défaut");
  });

  it("keeps characters outside the basic plane whole", () => {
    const text = "😀 tabs";
    const [range] = termRanges(text, ["tab"]);
    expect(text.slice(...range)).toBe("tab");
  });

  it("is empty when nothing matches", () => {
    expect(termRanges("Editor", ["zzz"])).toEqual([]);
  });
});
