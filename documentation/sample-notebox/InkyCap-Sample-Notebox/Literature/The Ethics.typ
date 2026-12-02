#import "/.inkycap/notebox.typ": *

#note(
  title: "The Ethics",
  description: "Literature note on Spinoza's Ethics as a structure: definitions, axioms and propositions, each proof citing the items it rests on.",
  aliases: ("Ethica", "Spinoza's Ethics"),
  date: "2026-11-02",
  zid: "20261102090000",
  source: <spinoza1677>,
  author: ("Spinoza, Benedict de",),
  year: 1677,
  translator: "Elwes, R. H. M.",
  status: "skimmed",
  rating: 3,
  tags: ("literature", "philosophy", "structure"),
)

= The Ethics

@spinoza1677, in R. H. M. Elwes's English translation.

#callout("info", title: "How to cite this book")[Like Otlet, Spinoza numbered everything, so the standard way to cite the _Ethics_ is by part and item rather than by page: "II P7" means Part II, Proposition 7. Those numbers are the same in every edition and translation.]

== Summary

I'm not reading this for its philosophy (God, mind, the emotions, freedom), at least not yet. I'm reading it for its _form_. The full Latin title is _Ethica Ordine Geometrico Demonstrata_, "Ethics demonstrated in geometrical order", and it's built like Euclid: each part begins with definitions and axioms, and every proposition after them comes with a proof that names the earlier items it depends on.

== How the book links itself

Two consecutive propositions from Part I, with their proofs in full @spinoza1677[I P1-P2]:

#callout("quote", title: "Part I")[
  *Prop. I.* Substance is by nature prior to its modifications.

  *Proof.* This is clear from Deff. iii. and v.

  *Prop. II.* Two substances, whose attributes are different, have nothing in common.

  *Proof.* Also evident from Def. iii. […]
]

The proof is little more than a set of links. "Def. iii." is an address, like a `zid`, and the proof says _why_ the link is there. Spinoza's book is a hypertext written before there was any way to click.

The proposition that the whole of Part II turns on is a good example of a heavily linked note:

#quote(block: true)[The order and connection of ideas is the same as the order and connection of things. @spinoza1677[II P7]]

Its proof is one line, "evident from Part i., Ax. iv." (The knowledge of an effect depends on and involves the knowledge of a cause.) Later proofs then cite II P7 back dozens of times. In InkyCap terms, II P7 is a note with very few outbound links and a huge number of backlinks.

#table(
  columns: 3,
  table.header([*Item*], [*Cites (outbound)*], [*Cited by (inbound)*]),
  [I Ax4], [nothing: it is an axiom], [II P7, and proofs in Part I],
  [II P7], [I Ax4], [dozens of later proofs],
  [I P1], [I Def3, I Def5], [I P5],
)

== Key ideas

- *Premises first, then propositions that cite them.* See #wikilink("Proofs that cite their premises").
- *A method for everything.* In the preface to Part III he says he will treat human emotions "as though I were concerned with lines, planes, and solids" @spinoza1677[III, preface].

== My thoughts

This is the opposite of a Zettelkasten in one way: Spinoza knew his conclusions before he wrote, and the order is fixed. In a Zettelkasten the order grows. But the citation habit is the same, and it's the habit I want: never link without saying why. See #wikilink("Say why a link exists").

#task[Come back to Part III (the emotions) after the proposal is submitted]
