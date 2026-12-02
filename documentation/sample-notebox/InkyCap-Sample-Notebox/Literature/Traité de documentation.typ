#import "/.inkycap/notebox.typ": *

#note(
  title: "Traité de documentation",
  description: "Literature note on Paul Otlet's 1934 treatise on the book and the document: his method for notes, cards versus registers, and the screen on the work table.",
  date: "2026-10-14",
  zid: "20261014093000",
  source: <otlet1934>,
  author: ("Otlet, Paul",),
  year: 1934,
  publisher: "Editiones Mundaneum",
  status: "reading",
  rating: 5,
  tags: ("literature", "documentation", "french"),
)

= Traité de documentation

@otlet1934

#callout("info", title: "How to cite this book")[Otlet numbered every section with decimal numbers, so I cite sections (§ 251.32) rather than pages. The numbers are the same in every printing, and the scanned copy I'm reading has its own page numbers that don't match the 1934 book anyway.]

== Summary

A huge book (about 450 pages in two columns) that tries to be a complete science of the book and the document, which Otlet calls _bibliologie_. It covers everything from paper and ink to libraries, encyclopedias, archives and international organizations. Two parts matter most for my project: his practical advice on how a researcher should take notes (§ 251.32), and the closing chapter where he imagines what documentation could become (§ 52).

== Key ideas <key-ideas>

- *The note is the raw material of intellectual work.* Not the book, not the library: the note. #wikilink("Notes are milestones and stand-ins") picks this up.
- *One element per card.* His _principe monographique_ is what the Zettelkasten literature now calls atomicity. My permanent note: #wikilink("One idea, one card").
- *Cards move; registers stay put.* He sets the card system (mobile) against the bound book or register (fixed), and prefers cards because they can be re-sorted. See #wikilink("Cards move, registers stay put").
- *The card file as a thinking machine.* See #wikilink("The card file as a thinking machine").
- *Every card gets a title and a classification number.* This is the ancestor of the `zid` property on my notes and of #wikilink("Universal Decimal Classification"), which he helped build.
- *The screen on the work table.* His third hypothesis in § 52: no books on the desk, only a screen and a telephone connected to a distant building that holds everything. See #wikilink("The screen on the work table").

== Quotations <quotations>

My translations follow each quotation. They are rough and meant for my own use.

#text(lang: "fr")[
  #quote(block: true)[L'élément matériel premier de tout travail intellectuel est la note. @otlet1934[§ 251.32]]
]
_The first material element of all intellectual work is the note._

#text(lang: "fr")[
  #quote(block: true)[Observer le principe monographique. Un élément, une fiche ; une fiche, un élément. @otlet1934[§ 251.32]]
]
_Observe the monographic principle. One element, one card; one card, one element._

#text(lang: "fr")[
  #quote(block: true)[Avoir soin de donner son titre, sa rubrique à chaque fiche et de lui assigner le numéro de classification de la table des matières de l'ouvrage. @otlet1934[§ 251.32]]
]
_Take care to give each card its title and its heading, and to assign it the classification number from the work's table of contents._

#text(lang: "fr")[
  #quote(block: true)[Dans l'élaboration de la pensée et de l'écrit, les notes sont à la fois des jalons et des représentants de réalités existantes. […] Aussi le répertoire est comparable à une « machine à penser ». @otlet1934[§ 251.32]]
]
_In working out thought and writing, notes are at once milestones and representatives of existing realities. […] So the card file is comparable to a "thinking machine."_

#text(lang: "fr")[
  #quote(block: true)[Deux méthodes générales sont en présence : fiches (feuilles) ou livres (registres). La première repose sur la mobilité des éléments composés, la seconde sur leur fixité. @otlet1934[§ 412.6]]
]
_Two general methods stand face to face: cards (sheets) or books (registers). The first rests on the mobility of the elements that make it up, the second on their fixity._

#text(lang: "fr")[
  #quote(block: true)[Ici la Table de Travail n'est plus chargée d'aucun livre. À leur place se dresse un écran et à portée un téléphone. @otlet1934[§ 52]]
]
_Here the work table is no longer loaded with any book. In their place stands a screen, and within reach a telephone._

#text(lang: "fr")[
  #quote(block: true)[Une telle hypothèse, un Wells certes l'aimerait. @otlet1934[§ 52]]
]
_Such a hypothesis, a Wells would surely love._

#callout("important")[That last line is the hinge of my proposal. Otlet names Wells in 1934, and Wells comes to Otlet's congress in Paris in 1937. See #wikilink("World Brain", label: "paris-1937", display: "the Paris speech") and #wikilink("Proposal - The Screen on the Work Table").]

== The kinds of notes Otlet lists

In § 251.32 he sorts a researcher's notes into four kinds. They map onto the folders of this notebox surprisingly well:

#table(
  columns: 2,
  table.header([*Otlet's kind of note*], [*Where it lives here*]),
  [Bibliographic notices: books worth knowing, reading or rereading], [`references.yml` and the References panel],
  [Quotations and extracts, with the exact source], [The Quotations section of each literature note],
  [Criticism of works, analysis of a paragraph or page], [The rest of each literature note],
  [Original ideas, sketches of hypotheses, outlines of articles], [`Notes/` and `Projects/`],
)

== My thoughts

He wrote this as an old man whose great project (the Mundaneum in Brussels) had lost its government support. The book is part manual and part manifesto, and it can switch from advice on card sizes to the future of humanity within a page. I find that charming rather than a flaw.

#highlight[Question to keep open: is a card file a machine for _thinking_ or a machine for _remembering_?] Wells mostly talks about memory. Otlet says thinking. My own notebox is trying to be both. Started a question note: #wikilink("What would a universal index forget", display: "What would a universal index forget?").

#task(done: true)[Find the section on note-taking]
#task(done: true)[Find where Otlet mentions Wells]
#task[Read the section on the decimal classification (§ 412.36)]
