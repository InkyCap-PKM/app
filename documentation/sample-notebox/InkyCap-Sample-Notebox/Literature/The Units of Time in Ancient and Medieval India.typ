#import "/.inkycap/notebox.typ": *

#note(
  title: "The Units of Time in Ancient and Medieval India",
  description: "Literature note on Takao Hayashi's 2017 survey of time units in Sanskrit texts, where the same unit names carry different ratios from text to text.",
  date: "2026-10-30",
  zid: "20261030110000",
  source: <hayashi2017>,
  author: ("Hayashi, Takao",),
  year: 2017,
  published-in: "History of Science in South Asia",
  doi: "10.18732/H2HT0H",
  status: "skimmed",
  rating: 4,
  tags: ("literature", "time", "measurement"),
)

= The Units of Time in Ancient and Medieval India

@hayashi2017

== Summary

A 116-page survey of the time units named in works written in Sanskrit and other Indian languages (and in Chinese translations of Buddhist works) on astronomy, medicine, law, cosmology, and Buddhist and Jain teaching, arranged text by text. Most of it is tables: for each work, the units from smallest to largest and how many of each make the next. Hayashi says what interests him is the variety:

#quote(block: true)[My main interest lies in the great variety of the names of the units and of the conversion ratios between them that these texts exhibit. @hayashi2017[p. 1]]

== The same names, different ratios <comparison>

The smallest everyday unit in many texts is the _nimeṣa_, "a twinkling" (a blink of the eye). Here are two texts side by side, with every unit expressed in nimeṣas. The figures come from Hayashi's tables @hayashi2017[pp. 4-5]; the conversion to nimeṣas is mine.

#table(
  columns: (auto, 1fr, 1fr),
  align: (left, right, right),
  table.header([*Unit*], [*Arthaśāstra* \ 2.20.29-38], [*Abhidhānacintāmaṇi* \ 2.50-52a]),
  [lava], [½], [36],
  [nimeṣa], [1], [1],
  [kāṣṭhā], [5], [18],
  [kalā], [150], [540],
  [muhūrta], [12,000], [194,400],
  [ahorātra (day and night)], [360,000], [5,832,000],
)

Both texts agree that a day-and-night has 30 muhūrtas. Below that they part ways. In the _Arthaśāstra_ the lava is _smaller_ than a nimeṣa; in the _Abhidhānacintāmaṇi_ it is 36 times larger.

#callout("example", title: "My arithmetic")[A day-and-night is 86,400 seconds. Dividing by the table:
- _Arthaśāstra_: $86400 / 360000 = 0.24$ seconds per nimeṣa, about the length of an actual blink.
- _Abhidhānacintāmaṇi_: $86400 / 5832000 approx 0.015$ seconds per nimeṣa, far quicker than any eye.

So the second "twinkling" is not a measured blink. It's a unit defined by its ratios.]

== Other ways of keeping time

- The _Arthaśāstra_ also defines the nālikā by a water clock: the time for a measured amount of water to run out through a hole in a jar, the hole sized by a gold wire of fixed weight and length @hayashi2017[p. 5].
- In a cosmological text, the gods' worlds keep different time. In Viṣṇu's world, "1 Viṣṇu's pala = 1 nimeṣa (twinkling) of Viṣṇu" @hayashi2017[p. 36]: a god's blink is a unit of time.

== Key ideas

- A unit is a convention, held together by its ratios to other units. See #wikilink("Time units are agreements about ratios").
- The nimeṣa is the poetic one: #wikilink("A unit as small as a blink").

== My thoughts

This connects to Shannon's warning that continuous entropy "is relative to the coordinate system" (#wikilink("A Mathematical Theory of Communication")), and to Sonic Pi, where a "beat" lasts as long as the tempo says (#wikilink("Code Music with Sonic Pi")).

It also made me think about my daily notes: a day is the one unit every text here agrees on.
