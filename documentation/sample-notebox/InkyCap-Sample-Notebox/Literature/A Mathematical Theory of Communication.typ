#import "/.inkycap/notebox.typ": *

#note(
  title: "A Mathematical Theory of Communication",
  description: "Literature note on the second half of Claude Shannon's 1948 paper: entropy for continuous signals, channel capacity with noise, and transmission within a tolerance.",
  date: "2026-10-23",
  zid: "20261023100500",
  source: <shannon1948>,
  author: ("Shannon, C. E.",),
  year: 1948,
  published-in: "The Bell System Technical Journal",
  doi: "10.1002/j.1538-7305.1948.tb00917.x",
  status: "reading",
  rating: 4,
  tags: ("literature", "information-theory", "reading-group"),
)
#set math.equation(numbering: "(1)")

= A Mathematical Theory of Communication

@shannon1948

#callout("note")[The paper appeared in two parts. This note covers the October 1948 instalment (Parts III to V, pages 623 to 656), which treats signals that vary continuously. Our reading group is doing this half first because it has the result everyone quotes about noise.]

== Summary

Shannon extends his measure of information (entropy) from messages made of separate symbols to signals that vary smoothly, like a voice on a telephone line. He then works out how much information a channel can carry when noise is added, and finally asks what "rate" means when perfect copying is impossible and we only need a copy that is good enough.

== Key ideas

=== Entropy, discrete and continuous <entropy>

For separate symbols with probabilities $p_1, ..., p_n$, Shannon recalls his definition @shannon1948[p. 628]:

$ H = - sum_(i=1)^n p_i log p_i $

and defines the continuous version for a probability density $p(x)$ "in an analogous manner":

$ H = - integral_(-oo)^oo p(x) log p(x) dif x $ <eq-continuous>

The two look alike, but @eq-continuous behaves differently. It depends on the units you measure in, and it can even be negative (see Quotations). I turned this into #wikilink("Information is a measure of choice").

=== Capacity with noise

Theorem 17 @shannon1948[p. 640]: a channel of bandwidth $W$, with white thermal noise of power $N$ and average transmitter power $P$, has capacity

$ C = W log (P + N) / N . $

Below this rate you can send with as few errors as you like, if your encoding is clever enough. Above it you can't. See #wikilink("Noise is the price of a channel").

=== Good enough copies

Part V opens by admitting that a continuous signal can never be copied exactly over a noisy channel, and then sets that aside as not the real question.

== Quotations

#quote(block: true)[In the discrete case the entropy measures in an absolute way the randomness of the chance variable. In the continuous case the measurement is relative to the coordinate system. @shannon1948[p. 631]]

#quote(block: true)[The entropy of a continuous distribution can be negative. @shannon1948[p. 631]]

#quote(block: true)[To approximate this limiting rate of transmission the transmitted signals must approximate, in statistical properties, a white noise. @shannon1948[p. 640]]

#quote(block: true)[Practically, we are not interested in exact transmission when we have a continuous source, but only in transmission to within a certain tolerance. @shannon1948[p. 646]]

== My thoughts

The third quotation is the strangest sentence I've read this month. The most efficient signal is the one that looks most like noise. Mallarmé would have liked that (see #wikilink("Chance is never abolished")).

"Relative to the coordinate system" also connects to Hayashi: a measurement that depends on the unit you chose. See #wikilink("Time units are agreements about ratios").

For the proposal, the last quotation is useful against Wells. A "planetary memory" does not need exact copies of everything, only copies within a tolerance, and someone decides the tolerance. Added to #wikilink("Chance and information").

#task(due: "2026-10-29", done: true)[Bring two questions about Theorem 17 to the reading group]
