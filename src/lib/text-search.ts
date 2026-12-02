// Matching typed search words against short pieces of interface text (setting
// names, descriptions), ignoring case and accents so "theme" finds "Thème".

/** A `[start, end)` stretch of the original text, in JavaScript string
 *  offsets (the form `HighlightedText` takes). */
export type TextRange = [number, number];

interface FoldedText {
  /** The text lower-cased with accents removed. */
  folded: string;
  /** For each character of `folded`, where its source character starts and
   *  ends in the original text. */
  starts: number[];
  ends: number[];
}

/** Lower-case one character and strip its accents ("É" becomes "e"). */
function foldChar(ch: string): string {
  return ch.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

function foldWithOffsets(text: string): FoldedText {
  let folded = "";
  const starts: number[] = [];
  const ends: number[] = [];
  let offset = 0;
  // `for…of` walks whole characters, so a character outside the basic plane
  // (two string positions) stays in one piece.
  for (const ch of text) {
    const f = foldChar(ch);
    for (let k = 0; k < f.length; k++) {
      starts.push(offset);
      ends.push(offset + ch.length);
    }
    folded += f;
    offset += ch.length;
  }
  return { folded, starts, ends };
}

/** Split a typed query into folded search words. Empty when the query is
 *  blank. */
export function searchTerms(query: string): string[] {
  return foldWithOffsets(query).folded.split(/\s+/).filter(Boolean);
}

/** Every place in `text` where one of `terms` appears, as ranges of the
 *  original text, sorted by start. */
export function termRanges(text: string, terms: readonly string[]): TextRange[] {
  const { folded, starts, ends } = foldWithOffsets(text);
  const ranges: TextRange[] = [];
  for (const term of terms) {
    let from = folded.indexOf(term);
    while (from !== -1) {
      ranges.push([starts[from], ends[from + term.length - 1]]);
      from = folded.indexOf(term, from + term.length);
    }
  }
  return ranges.sort((a, b) => a[0] - b[0]);
}

/** `text` lower-cased with accents removed, for checking whether it contains
 *  a word from `searchTerms`. */
export function foldForSearch(text: string): string {
  return foldWithOffsets(text).folded;
}
