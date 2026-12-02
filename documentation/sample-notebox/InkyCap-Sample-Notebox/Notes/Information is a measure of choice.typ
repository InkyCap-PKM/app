#import "/.inkycap/notebox.typ": *

#note(
  title: "Information is a measure of choice",
  description: "Shannon's entropy measures how much choice a source has among possible messages, not what the messages mean.",
  aliases: ("entropy",),
  date: "2026-10-23",
  zid: "20261023114500",
  stage: "draft",
  tags: ("permanent", "information-theory"),
)

= Information is a measure of choice

Shannon's entropy, $H = - sum_i p_i log p_i$ @shannon1948[p. 628], is largest when every message is equally likely and zero when one message is certain. It measures how uncertain we are about _which_ message the source will choose. It says nothing about what any message means.

Two consequences I keep coming back to:

+ A source that always says the same thing carries no information, however important the thing is.
+ For continuous signals the measure depends on the units chosen: "the measurement is relative to the coordinate system" @shannon1948[p. 631]. Differences between two entropies survive a change of units; a single entropy doesn't.

The second point is why the definition still works: what matters in practice is the difference between what was sent and what arrived.

== Links

- #wikilink("Noise is the price of a channel"): the difference that matters.
- #wikilink("Chance is never abolished"): entropy is chance, measured.
- #wikilink("Time units are agreements about ratios"): another measurement that only makes sense relative to its units.
