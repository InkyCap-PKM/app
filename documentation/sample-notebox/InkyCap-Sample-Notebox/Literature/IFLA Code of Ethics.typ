#import "/.inkycap/notebox.typ": *

#note(
  title: "IFLA Code of Ethics",
  description: "Literature note on the 2012 IFLA Code of Ethics for Librarians and other Information Workers, comparing the English and French versions.",
  aliases: ("Code d'éthique de l'IFLA",),
  date: "2026-10-21",
  zid: "20261021161500",
  source: <ifla2012>,
  author: ("International Federation of Library Associations and Institutions",),
  year: 2012,
  publisher: "IFLA",
  status: "done",
  rating: 4,
  tags: ("literature", "ethics", "french"),
)

= IFLA Code of Ethics

@ifla2012, read alongside the French version @ifla2012fr.

== Summary

Six sections of short "ethical propositions" for librarians and other information workers, approved by IFLA's Governing Board in August 2012. The code says itself that it is a model for national associations, not a rulebook: "Full compliance with this code is not expected" @ifla2012[p. 1]. The sections are:

+ Access to information
+ Responsibilities towards individuals and society
+ Privacy, secrecy and transparency
+ Open access and intellectual property
+ Neutrality, personal integrity and professional skills
+ Colleague and employer/employee relationship

== Key ideas

- *Access for all is the core mission* (§ 1), including access free of cost wherever possible.
- *Confidentiality is part of access* (§ 3). People only use a library freely if what they look at stays private. See #wikilink("Universal access needs privacy").
- *Neutrality is something you do* (§ 5): publish your selection policies, keep personal beliefs apart from professional duties. See #wikilink("Neutrality is a practice, not a position").

== Comparing the English and French versions <translation>

I read both because my proposal quotes Otlet in French, and I wanted to see how a carefully translated professional text shifts. The differences are small but telling.

#table(
  columns: (1fr, 1fr, 1.2fr),
  table.header([*English* @ifla2012], [*French* @ifla2012fr], [*What shifts*]),
  [other information workers], [#text(lang: "fr")[autres professionnel(le)s de l'information]], ["Workers" become "professionals", and the French marks gender inclusively.],
  [Privacy, secrecy and transparency (§ 3)], [#text(lang: "fr")[Vie privée, intimité, transparence]], ["Secrecy" becomes _intimité_, closer to "intimacy" or "private life".],
  [user data is not shared beyond the original transaction (p. 3)], [#text(lang: "fr")[les données ne soient pas utilisées à d'autres fins que celle de l'usage pour lequel elles ont été recueillies] (p. 4)], [English limits _sharing_ to one transaction; French limits _use_ to the purpose the data was collected for.],
  [strictly committed to neutrality (§ 5, p. 4)], [#text(lang: "fr")[strictement tenus à la neutralité] (p. 5)], [Committed (a choice) versus _tenus_, held or bound (a duty).],
  [Neutrality results in the most balanced collection (p. 4)], [#text(lang: "fr")[Cette attitude s'exprime dans la constitution de collections […] les plus équilibrés possibles] (p. 5)], [A result versus an expression: in French, balance is how neutrality shows, not what it produces.],
)

#callout("tip", title: "Why this matters for the proposal")[The French purpose limit is closer to how data protection law usually works, and it's a stronger rule for a "planetary memory": you may keep the record, but only use it for what it was collected for. Wells never asks what his encyclopaedia's indexes may be _used_ for.]

== Quotations

#quote(block: true)[The core mission of librarians and other information workers is to ensure access to information for all for personal development, education, cultural enrichment, leisure, economic activity and informed participation in and enhancement of democracy. @ifla2012[p. 2]]

#quote(block: true)[The relationship between the library and the user is one of confidentiality and librarians and other information workers will take appropriate measures to ensure that user data is not shared beyond the original transaction. @ifla2012[p. 3]]

#text(lang: "fr")[
  #quote(block: true)[La mission fondamentale des bibliothécaires et autres professionnel(le)s de l'information est d'assurer à tou(te)s l'accès à l'information […]. @ifla2012fr[p. 2]]
]

== My thoughts

Otlet and Wells both imagine a central catalogue of everything and never mention the people who look things up. The IFLA code is almost entirely about those people. Putting the two side by side is the third section of #wikilink("Proposal - The Screen on the Work Table").
