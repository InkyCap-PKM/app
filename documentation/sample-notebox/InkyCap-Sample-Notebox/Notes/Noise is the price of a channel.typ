#import "/.inkycap/notebox.typ": *

#note(
  title: "Noise is the price of a channel",
  description: "Shannon shows that a noisy channel still has a definite capacity: noise limits how fast information can travel without errors, but doesn't stop it.",
  aliases: ("channel capacity",),
  date: "2026-10-23",
  zid: "20261023150000",
  stage: "draft",
  tags: ("permanent", "information-theory"),
)

= Noise is the price of a channel

Every real channel adds noise. Shannon's result is that noise doesn't make communication impossible; it sets a price. A channel of bandwidth $W$, signal power $P$ and noise power $N$ can carry

$ C = W log (P + N) / N $

per second with as few errors as you like, and no more @shannon1948[p. 640].

Two surprises in the same pages:

- The best signals "must approximate, in statistical properties, a white noise" @shannon1948[p. 640]. To get the most through, a message has to look like noise.
- For smooth signals, perfect copying is impossible anyway, so the useful question is how faithful a copy you need: "transmission to within a certain tolerance" @shannon1948[p. 646].

For a "planetary memory" (#wikilink("A planetary memory")), the second point matters most. Every copy of a record is a transmission, and someone decides the tolerance.

== Links

- #wikilink("Information is a measure of choice"): the measure being transmitted.
- #wikilink("The switchboard as a model of linking"): Sandburg's Mary works in the system Shannon's employer ran.
