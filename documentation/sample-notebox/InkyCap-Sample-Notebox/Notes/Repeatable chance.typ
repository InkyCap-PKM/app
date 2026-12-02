#import "/.inkycap/notebox.typ": *

#note(
  title: "Repeatable chance",
  description: "A seeded random number generator gives chance you can repeat: the dice are thrown once, in advance, and the results read back in order.",
  aliases: ("pseudorandomness", "random seed"),
  date: "2026-10-26",
  zid: "20261026220000",
  stage: "draft",
  tags: ("permanent", "chance", "music"),
)

= Repeatable chance

Sonic Pi's random numbers are not random. They come from a list made in advance, as if someone had rolled a die a hundred times and written down the results; setting a "seed" jumps to a fixed place in the list @aaron2016[p. 20]. Same seed, same melody, every time.

That turns chance into a tool. You can audition seeds like you audition chords: 3 sounds dull, 3000 sounds right, and 3000 will still sound right tomorrow. The surprise happens once, when you first hear it, and afterwards it's a choice.

This is the opposite of Mallarmé, where the throw can never be undone or repeated (#wikilink("Chance is never abolished")). Or is it? A seeded sequence is still unpredictable until you've heard it once. The chance hasn't been abolished, only recorded.

== Links

- #wikilink("Code Music with Sonic Pi", label: "random-seeds"): the code, with `use_random_seed 3`.
- #wikilink("Information is a measure of choice"): a seeded sequence has zero information for someone who knows the seed, and plenty for someone who doesn't.
