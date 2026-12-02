#import "/.inkycap/notebox.typ": *

#note(
  title: "Un coup de dés jamais n'abolira le hasard",
  description: "Literature note on Mallarmé's 1897 poem, where the white space of the page is part of the poem, with his own preface on how to read it.",
  aliases: ("Un coup de dés", "A Throw of the Dice"),
  date: "2026-10-27",
  zid: "20261027203000",
  source: <mallarme1897>,
  author: ("Mallarmé, Stéphane",),
  year: 1897,
  published-in: "Cosmopolis",
  status: "done",
  rating: 5,
  tags: ("literature", "poetry", "french", "chance"),
)

= Un coup de dés jamais n'abolira le hasard

@mallarme1897

#callout("note")[I'm reading the version first printed in the magazine _Cosmopolis_ in May 1897, from the Wikisource transcription, because it includes Mallarmé's own preface. The translations are mine and very rough. The layout below is an approximation: in print, the poem spreads across double pages, with words placed all over them in different sizes of type.]

== Summary

"A throw of the dice will never abolish chance." The title sentence runs through the whole poem in large capitals, broken up across the pages, while smaller phrases (a shipwreck, a master hesitating to throw, a feather, a constellation) branch off it in every direction. The white space between words is meant to be read: it slows down or speeds up the reading, the way rests do in music.

== The preface: how to read white space <preface>

Mallarmé's preface, "Observation relative au poème", explains the method:

#text(lang: "fr")[
  #quote(block: true)[Les “blancs,” en effet, assument l’importance, frappent d’abord […]. @mallarme1897]
]
_The "blanks", in fact, take on importance, and strike the eye first._

#text(lang: "fr")[
  #quote(block: true)[[…] résulte, pour qui veut lire à haute voix, une partition. @mallarme1897]
]
_The result, for anyone who wants to read aloud, is a score._

He says the influence is "la Musique entendue au concert", music heard in concert, and that the unit of the poem is no longer the line but the whole page, seen at once.

== An excerpt, with its spacing

#verse("                        RIEN

            de la mémorable crise

                   ou se fut l'évènement accompli

                        en vue de tout résultat nul

                                                      humain

                          N'AURA EU LIEU

            une élévation ordinaire verse l'absence

                                    QUE LE LIEU", lang: "fr")

_Nothing … of the memorable crisis … will have taken place … but the place._

The poem ends, alone at the bottom of the last page:

#verse("                    Toute Pensée émet un Coup de Dés", lang: "fr")

_Every thought sends out a throw of the dice._

== Key ideas

- *White space carries meaning.* A gap is a pause, an emphasis, a change of voice. See #wikilink("White space carries meaning").
- *Chance can't be cancelled.* Even the most deliberate act (the master's throw) stays a throw. See #wikilink("Chance is never abolished").
- *The page as a score.* This is why the poem needs a verse block that keeps every space, not an ordinary paragraph, which would collapse them.

== My thoughts

Sonic Pi's book explains random numbers by imagining you "roll a dice 100 times" and write down the results (#wikilink("Code Music with Sonic Pi")). Mallarmé's dice and Sonic Pi's dice ask the same question from opposite ends: can a throw ever be repeated? Notes so far: #wikilink("Repeatable chance").

I tried a poem of my own that uses spacing like this: #wikilink("Switchboard").
