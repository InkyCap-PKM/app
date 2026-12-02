#import "/.inkycap/notebox.typ": *

#note(
  title: "Reading Group",
  description: "The department's weekly information-theory reading group: when it meets, what we're reading, and my notes from each session.",
  date: "2026-10-15",
  zid: "20261015150000",
  due: "2026-10-15",
  recurrence: (freq: "week", interval: 1, by-day: ("th",)),
  tags: ("reading-group", "information-theory"),
)

= Reading Group

Thursdays at 3:30, in the seminar room on the fourth floor. The *due* date and *Repeat* rule in this note's properties make it show up in the Agenda every Thursday, with no end date.

== Reading list

#table(
  columns: (auto, 1fr, auto),
  table.header([*Weeks*], [*Reading*], [*My notes*]),
  [1-3], [Shannon, Parts III-V (October 1948 instalment)], [#wikilink("A Mathematical Theory of Communication")],
  [4-5], [Shannon, Parts I-II (July 1948 instalment)], [],
  [6], [Open session: bring something that surprised you], [#wikilink("Code Music with Sonic Pi")?],
)

== Sessions

=== 15 October

First meeting. Six of us. Agreed to start with the second half of Shannon's paper because the group wanted the noise theorem early, and to come back to Parts I and II after.

=== 22 October

Sections 18 to 21: sets of functions, continuous entropy. Long argument about why entropy can be negative for a continuous distribution. Settled on: because the zero point depends on the units you measure in. See #wikilink("Information is a measure of choice").

=== 29 October

Theorem 17 and channel capacity. My two questions (#wikilink("A Mathematical Theory of Communication")): (1) why must the best signal look like white noise? (2) what is the "tolerance" in Part V, in plain terms? We got through the first.

=== 5 November

Part V, fidelity. Answered my second question: the tolerance is whatever measure of "close enough" you agree on in advance, and Shannon's result holds for any reasonable choice of it.
