#import "/.inkycap/notebox.typ": *

#note(
  title: "Code Music with Sonic Pi",
  description: "Literature note on Sam Aaron's short book about live coding music in Sonic Pi: live loops, tempo, and random numbers that repeat when seeded.",
  date: "2026-10-26",
  zid: "20261026210000",
  source: <aaron2016>,
  author: ("Aaron, Sam",),
  year: 2016,
  publisher: "Raspberry Pi (Trading) Ltd.",
  status: "reading",
  rating: 5,
  tags: ("literature", "music", "code", "chance"),
)

= Code Music with Sonic Pi

@aaron2016

== Summary

A short, cheerful book of ten chapters by the creator of Sonic Pi, a free program where you make music by writing code while it plays ("live coding"). Each chapter builds one kind of sound: drum loops, melodies, bass lines, random riffs. Not something I expected to take notes on, but one evening's play turned into two permanent notes.

== Key ideas

=== The live loop

The basic building block is a loop you can change while it's running @aaron2016[p. 5]:

```ruby
live_loop :beats do
  sample :bd_haus
  sleep 0.5
end
```

`sleep 0.5` means "wait half a beat". How long a beat lasts in seconds isn't fixed: it depends on the tempo.

=== Tempo makes the beat <tempo>

Change `use_bpm` while the loop plays and "everything just got faster yet kept in time" @aaron2016[p. 13]:

```ruby
live_loop :amen_break do
  use_bpm 30
  sample :loop_amen, beat_stretch: 2
  sleep 2
end
```

So a beat is like a nimeṣa in Hayashi's tables: a unit defined by its relation to other units, not by a fixed length. See #wikilink("Time units are agreements about ratios").

=== Random, but repeatable <random-seeds>

The chapter I came for @aaron2016[pp. 19-20]:

```ruby
live_loop :random_riff do
  use_synth :dsaw
  use_random_seed 3
  notes = (scale :e3, :minor_pentatonic).shuffle
  play notes.tick, release: 0.25, cutoff: 80
  sleep 0.25
end
```

Setting the seed to 3 gives the same "random" shuffle every time. Change it to 3000 and you get a completely different melody, also the same every time.

#quote(block: true)[Imagine if you were to roll a dice 100 times and write down the result of each roll onto a piece of paper. Sonic Pi has the equivalent of this list of results, which it uses when you ask for a random value. @aaron2016[p. 20]]

== My thoughts

The dice! Sonic Pi explains its randomness with the same image as Mallarmé's poem (#wikilink("Un coup de dés jamais n'abolira le hasard", display: "Un coup de dés")), and comes to the opposite conclusion: here, chance _is_ abolished, because the dice were thrown once, in advance, and written down. See #wikilink("Repeatable chance").

The book's motto, from its welcome page, is going on a sticky note above my desk: "with live coding there are no mistakes - only opportunities!" @aaron2016

#task(done: true)[Install Sonic Pi]
#task[Try a riff in the Lydian mode and find a seed I like]
