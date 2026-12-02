#import "/.inkycap/notebox.typ": *

#note(
  title: "Proposal - The Screen on the Work Table",
  description: "Extended abstract for the 2027 colloquium: Otlet's and Wells's visions of universal access, read against the IFLA code's ethics of access, privacy and neutrality.",
  date: "2026-11-03",
  zid: "20261103090000",
  collection: ("Colloquium 2027",),
  due: "2026-11-13",
  task: true,
  word-limit: 1000,
  derived-from: (
    link-ref("The screen on the work table"),
    link-ref("A planetary memory"),
    link-ref("Assembling comes before digesting"),
    link-ref("Universal access needs privacy"),
    link-ref("Neutrality is a practice, not a position"),
  ),
  tags: ("project", "conference", "draft"),
)
#set heading(numbering: "1.")

#align(center)[
  #text(size: 1.4em, weight: "bold")[The Screen on the Work Table] \
  #text(size: 1.1em)[Otlet, Wells and the Ethics of a Planetary Memory] \
  #v(0.3em)
  Athena Otlet \
  #text(size: 0.9em)[Extended abstract for the Colloquium on Documentation and Its Futures 2027]
]

#callout("success", title: "Submitted 13 November 2026")[This is the version I sent. The annotation and the suggested edit below are notes to myself for the full paper.]

#heading(numbering: none, outlined: false)[Abstract]

In 1934, Paul Otlet imagined a work table with no books on it: only a screen and a telephone, connected to a distant building that held every document in the world. Three years later H. G. Wells told a documentation congress in Paris that its work was "the beginning of a world brain". Both visions are now often read as prophecies of the web. This paper reads them instead as _request systems_, in which every act of looking something up passes through a centre, and asks what that design takes for granted about the people making requests. Setting Otlet's _Traité de documentation_ and Wells's _World Brain_ against the 2012 IFLA Code of Ethics, in its English and French versions, I argue that the two visionaries share three silences: about who handles the requests, about who decides what is "digested" into common knowledge, and about what the centre may do with the record of who asked for what. The IFLA code, written by and for the people Otlet and Wells left out of the picture, makes each silence visible. I close by suggesting that the most useful legacy of these visions is not the screen but the question they never asked: what a universal index should be allowed to remember.

= Two visions of the desk <sec-desk>

At the end of his _Traité de documentation_, Otlet sets out three "optimal" hypotheses for the future of documentation @otlet1934[§ 52]. The third is the one he calls realistic:

#text(lang: "fr")[#quote(block: true)[Ici la Table de Travail n'est plus chargée d'aucun livre. À leur place se dresse un écran et à portée un téléphone. @otlet1934[§ 52]]]

Far away, in "un édifice immense", a qualified permanent staff finds the requested page and makes it appear on the reader's screen. Otlet adds, almost in passing: "Une telle hypothèse, un Wells certes l'aimerait."#footnote[Translations from Otlet and from the French IFLA code are my own. Otlet is cited by his decimal section numbers, which are stable across printings.]

Wells did love it, or something very like it. In 1937 he proposed a "Permanent World Encyclopaedia", an index to all knowledge kept up to date by permanent staff and copied on microfilm, so that it "need not be concentrated in any one single place" @wells1938[p. 87]. With it, he claimed, there was "no practical obstacle whatever" to "a complete planetary memory for all mankind" @wells1938[p. 86].

#annotation(by: "Athena Otlet", on: "2026-11-05")[In the full paper, give Otlet's first two hypotheses a paragraph each. The first (a pure mind needing no documents) makes the third look modest.]

= A world brain, digested <sec-wells>

Wells presented the idea at the World Congress of Universal Documentation in Paris on 20 August 1937, telling the delegates that their work "is in fact nothing less than the beginning of a world brain, a common world brain" @wells1938[p. 91]. The congress grew out of the documentation movement Otlet had helped to found.

Wells's account has two stages. First comes "assembling", the collection and indexing he saw at the congress; then "digesting", which he describes as "only a step — a considerable and difficult step but, none the less, an obvious step" @wells1938[p. 76]. In the Paris speech the second stage has no agent at all: "What is gathered will be digested and the results returned through the channels of education, literature and the press to the whole world" @wells1938[p. 92]. Wells also cannot settle whether the brain is centralized. In one essay it is "unified, if not a centralized" @wells1938[p. 85]; in the speech it is "plainly" to be "a centralized and uniform organization" @wells1938[p. 91].

= Who answers the telephone? <sec-ethics>

Both visions describe the documents and the machinery, and say almost nothing about the people at either end of the line. The IFLA Code of Ethics @ifla2012 is, by contrast, almost entirely about them. Three of its principles bear directly on a request system.

*Access.* The code's "core mission" is "access to information for all" @ifla2012[p. 2]. Otlet and Wells would agree.

*Privacy.* The code also states that "the relationship between the library and the user is one of confidentiality" @ifla2012[p. 3]. A system in which every request passes through a centre is, by design, a record of what everyone asked for. #suggestion(kind: "replace", old: [Neither Otlet nor Wells mentions this.], note: "Too absolute? Otlet does mention the staff, just not what they know.", by: "Athena Otlet", on: "2026-11-06")[Neither Otlet nor Wells considers what the centre learns from the requests themselves.] The French version is stricter than the English: data may not be used "à d'autres fins que celle de l'usage pour lequel elles ont été recueillies" @ifla2012fr[p. 4], a limit on _use_ rather than on _sharing_.

*Neutrality.* Finally, the code asks for neutrality, but defines it through practice: selection policies are to be defined and published @ifla2012[p. 4]. Wells's anonymous "digesting" is exactly the kind of choice the code would require to be made in the open.

= Contribution <sec-contribution>

Read as prophecies, Otlet and Wells are mostly right, and that is not very interesting. Read as designs, their visions show an assumption that still shapes information systems: that the centre of a universal memory is neutral, and that the record of who asks is not part of the memory. @sec-ethics shows that the profession that actually staffs such centres has long thought otherwise. The full paper will extend the comparison to Otlet's card-file method @otlet1934[§ 251.32], in which the researcher, not the centre, does the digesting.

#bibliography("/references.yml", title: [Works cited])
