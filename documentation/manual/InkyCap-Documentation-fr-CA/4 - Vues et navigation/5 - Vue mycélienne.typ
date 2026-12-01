#import "/.inkycap/notebox.typ": *
#set text(lang: "fr", region: "CA")

#note(
  title: "Vue mycélienne",
  description: "La Vue mycélienne est une carte interactive de votre boîte de notes qui fait remonter les liens latents et les concepts émergents, révélant l'endroit où vos connaissances veulent croître ensuite.",
  tags: ("documentation",),
)

= Vue mycélienne

La *Vue mycélienne* est une carte interactive du contenu de votre boîte de notes qui vous aide à découvrir l'endroit où votre pensée pourrait vouloir croître ensuite. #highlight[Ses suggestions statistiques s'affinent à mesure que votre boîte de notes grandit], bien que plusieurs de ses signaux soient utiles dès la première poignée de notes. Elle tire parti des liens wiki, mais elle _*n'est pas*_ une vue de la façon dont vos notes se lient ensemble (ce n'est pas une vue typique de graphe de connaissances). La Vue mycélienne lit l'écriture autour d'une note et fait remonter plusieurs sortes d'occasions pour vos intérêts, votre recherche ou votre direction d'écriture :

- Les *liens latents* sont des pages que vous avez déjà, qui sont mentionnées par leur nom ailleurs dans vos notes, mais qui ne sont pas présentement liées. La vue vous les signale pour que vous puissiez les connecter d'un clic.
- Les *concepts émergents* sont un mot ou une expression qui tend à revenir à travers vos notes, mais qui n'a pas encore de page à lui. La vue vous propose de créer cette page pour vous.
- Les *notes apparentées* sont des notes dont l'écriture ressemble de près à votre note d'ancrage, mais sans aucune chaîne de liens entre elles ; deux cercles de pensée qui ne se touchent jamais.
- Le panneau *Croissance* en ajoute deux autres : les _pages peu développées_ (des notes souvent référencées, mais à peine rédigées) et les _questions ouvertes_ (des phrases que vous avez écrites dans vos notes et qui se terminent par un point d'interrogation (`?`)).

La Vue mycélienne vise à vous aider à répondre à la question _« Où votre savoir veut-il croître? »_

#callout("note")[
Ce n'est pas un navigateur de rétroliens. Si vous voulez suivre les liens que vous avez délibérément créés, voir #wikilink("4 - Liens et rétroliens"). La Vue mycélienne sert à trouver les connexions que vous n'avez _pas_ encore faites.
]

== Ouvrir la vue

La Vue mycélienne s'ouvre dans son propre onglet, construite autour de la note d'où vous partez (la *note d'ancrage*). Il y a trois façons d'y entrer :

+ *Depuis la barre d'outils de l'éditeur*, vous pouvez cliquer sur l'icône de circuit cérébral dans le groupe de droite de l'en-tête de l'éditeur. Son infobulle indique « Vue mycélienne ancrée à partir de cette note ».
+ *Depuis la palette de commandes*, vous pouvez lancer *Ouvrir la vue mycélienne* (sous la catégorie Outils), ou appuyer sur `Ctrl+Shift+Y` pendant qu'une note est ouverte.
+ *Depuis un lien wiki*, vous pouvez faire un clic droit sur n'importe quel lien wiki dans votre texte et choisir *Ouvrir dans un onglet Vue mycélienne*. Cela ancre la nouvelle vue sur la _cible_ du lien plutôt que sur votre note courante.

L'onglet porte le nom de la note d'ancrage. Vous pouvez en lire davantage sur l'endroit où vivent ces onglets et panneaux dans #wikilink("1 - L'interface InkyCap").

#callout("important")[
L'analyse statistique de la Vue mycélienne a besoin de matière pour travailler, donc elle évolue avec votre boîte de notes. *Les liens latents fonctionnent dès vos premières notes* (il s'agit d'une simple correspondance de noms). Les *concepts émergents* s'activent à *10 notes*, fonctionnent en mode provisoire de « croissance précoce » jusqu'à environ *50 notes* (la vue affiche un petit avis), et atteignent leur pleine force au-delà. Continuez d'écrire, et elle s'améliorera, surtout à mesure que vous atteignez des milliers de notes.
]

== Lire le graphe

Le graphe affiche des nœuds (des boîtes) reliés par des chemins (des lignes). La *légende* le long du bas nomme les cinq sortes de nœuds, chacune avec sa propre couleur :

- *Note d'ancrage* est la note autour de laquelle votre vue est construite. Tout le reste est trouvé en relation avec elle.
- *Lien latent* (ambre, pointillé) est une page existante mentionnée dans votre écriture sans lien. Le nœud affiche le nom de la page et un extrait de l'endroit où elle a été mentionnée, avec une étiquette comme « mentionné dans 3 notes ».
- *Concept émergent* (brun) est un terme récurrent sans page encore. Son nœud est étiqueté « Page potentielle » et montre où le terme ne cesse d'apparaître, avec une étiquette comme « émergé de 4 notes ».
- *Note apparentée* (sarcelle, pointillé) est une note très semblable à votre ancre, sans aucune chaîne de liens entre elles. Son nœud énumère le vocabulaire distinctif que les deux notes partagent, ce qui constitue souvent en soi une amorce d'écriture.
- *Note source* (gris) est une note existante qui a contribué à l'un de ces signaux, affichée pour que vous puissiez voir d'où vient une suggestion. Une petite icône de pousse sur une note marque une page peu développée (voir le panneau Croissance ci-dessous).

Les lignes entre les nœuds sont des *chemins*. Elles signifient que deux nœuds partagent une connexion. Les liens wiki ordinaires apparaissent comme de pâles lignes grises ; les connexions latentes et émergentes reçoivent leur propre style ambre et brun. *Survolez n'importe quelle boîte* pour mettre en lumière seulement ses chemins et estomper tout le reste, ce qui facilite le suivi d'un seul fil.

#callout("tip")[
Ne vous souciez pas des couleurs et des épaisseurs au début. La façon la plus simple d'utiliser la vue est de chercher les boîtes ambre et brunes (ce sont les suggestions) et d'ignorer le reste jusqu'à ce que quelque chose attire votre œil.
]

=== Où vit le détail à l'appui

Pour garder la carte lisible, le graphe reste délibérément clairsemé. Le détail supplémentaire (les décomptes, les extraits, les notes qui ont fait remonter un signal) vit dans le *panneau latéral*.

== Agir sur ce que vous trouvez

La vue n'est pas seulement à regarder. Chaque suggestion est une action cliquable :

- *Cliquez sur une note source ou une note apparentée* pour recentrer la vue entière autour d'elle. Une flèche *Retour* apparaît dans la barre d'outils pour que vous puissiez retracer vos pas.
- *Cliquez sur un lien latent* pour ouvrir un petit sélecteur listant chaque endroit où le terme a été mentionné. En choisir un ouvre cette note à l'endroit exact, prêt pour que vous enveloppiez la mention d'un lien.
- *Cliquez sur un concept émergent* pour créer une page pour lui. Les termes courts deviennent une nouvelle note d'emblée ; les expressions plus longues vous laissent d'abord raccourcir le titre. La nouvelle note arrive préremplie avec un titre et une liste « Émergé de » de liens de retour vers les notes d'où l'idée provient, et s'ouvre comme brouillon Composer : l'onglet *Composer* du panneau de droite présente sous forme de fiches les passages où le terme revient dans ces notes, prêts à copier dans la nouvelle page (voir #wikilink("4 - Rouleau de journal") pour le fonctionnement des fiches Composer).
- *Faites un clic droit sur n'importe quelle note* du graphe (l'ancre, une note source, une note apparentée ou la page d'un lien latent) et choisissez *Ouvrir dans un nouvel onglet* pour lire plutôt son contenu dans l'éditeur ; utile quand vous voulez constater par vous-même ce qui rend une note apparentée avant de recentrer la vue sur elle.

#callout("note")[
Un terme ne compte comme concept émergent que s'il apparaît dans *au moins deux* notes. Un mot utilisé une seule fois n'est qu'un mot, pas encore une idée pour la Vue mycélienne.

Seul le texte que vous écrivez dans le corps de vos notes est compté. Les noms à l'intérieur des liens wiki, les étiquettes, les noms de fichiers d'images et le code sont laissés de côté, si bien que le nom d'une page ou d'une personne liée ne vous est jamais proposé comme nouvelle page. Les titres de section aident à déterminer quelles notes sont apparentées, mais ne produisent jamais de suggestion à eux seuls : les libellés qu'un modèle place dans de nombreuses notes (un titre « Main Findings », par exemple) ne sont donc pas proposés comme pages.

Les expressions sont préférées aux mots isolés. Un mot isolé n'est suggéré que s'il est utilisé plus d'une fois dans une note et surtout dans des notes proches de votre ancre, et un mot qui apparaît presque toujours au sein d'une expression plus longue est proposé sous la forme de cette expression. Quand un voisinage n'offre que quelques suggestions solides, la vue n'affiche que celles-là plutôt que de combler l'espace avec des suggestions faibles.
]

== Se déplacer

La barre d'outils et les contrôles à l'écran vous laissent explorer confortablement :

- *Profondeur* est un menu déroulant (1, 2 ou 3 ; 2 par défaut) qui définit jusqu'où, à partir de l'ancre, la vue cherche de la matière connexe. Des nombres plus élevés jettent un filet plus large.
- *Recalculer* est le bouton à flèche circulaire qui reconstruit la vue à partir du contenu actuel de votre boîte de notes.
- *Déplacer et zoomer* vous laisse faire glisser le canevas, utiliser les touches fléchées ou le pavé à l'écran, défiler pour zoomer, ou appuyer sur les boutons `+` et `−`. *Ajuster à la vue* recentre tout et s'exécute automatiquement à l'ouverture de la vue.
- *Légende comme filtre* vous laisse cliquer sur n'importe quel élément de la légende pour masquer ou afficher ce genre de boîte, afin de vous concentrer, disons, sur les seuls concepts émergents. Cliquer plutôt sur *Note d'ancrage* met en lumière votre ancre. Elle pulse si elle est à l'écran, ou luit vers le bord si elle a défilé hors de vue.
- *À propos de la vue mycélienne* est l'icône ⓘ à côté de la légende. Elle ouvre un panneau d'aide, intitulé « Où votre savoir veut-il croître? », qui explique les boîtes, les chemins et les contrôles. Appuyez sur Échap ou cliquez ailleurs pour le faire disparaître.

== Le panneau latéral : Contexte lié, Croissance et Filtrage

Lorsqu'une Vue mycélienne est active, le panneau de droite offre trois onglets.

=== Contexte lié

Ce sont les notes que vous avez déjà liées à votre ancre, qui n'ont pas soulevé de nouveau signal (gardées hors du graphe à dessein, mais listées ici pour que vous ne les perdiez pas de vue). Vous pouvez filtrer la liste, la trier *Par connexions* ou *Par nom*, et déployer n'importe quelle rangée pour voir ce vers quoi elle lie. Survoler une note de contexte met en évidence ses connexions dans le graphe, et vice versa.

=== Croissance

L'onglet Croissance (icône de pousse) recueille deux signaux qui encombreraient le graphe, mais qui méritent un coup d'œil :

- *Pages peu développées* sont des notes de ce voisinage que beaucoup d'autres notes référencent, mais qui contiennent très peu d'écriture ; un carrefour vers lequel tout le monde pointe, sans rien dedans. Cliquez sur l'une d'elles pour l'ouvrir, prête à être développée. Ces mêmes notes portent une petite icône de pousse dans le graphe.
- *Questions ouvertes* sont des phrases interrogatives littérales trouvées dans votre écriture autour de l'ancre. Elles sont souvent le témoignage le plus fidèle de ce que vous vouliez élucider. Cliquez sur l'une d'elles pour sauter à l'endroit exact dans la note.

Certaines pages sont courtes à dessein (un carrefour qui n'existe que pour pointer ailleurs, disons) et n'ont pas besoin d'être développées. Faites un clic droit sur l'une d'elles et choisissez *Masquer des pages peu développées* pour la garder hors de cette liste désormais. Les pages masquées sont consignées dans `.inkycap/mycelial-hub-exclusions.txt`, et *Modifier les pages masquées…* sous la liste ouvre ce fichier pour que vous puissiez revoir ou annuler des masquages passés. Chaque section de Croissance peut être repliée ou dépliée séparément en cliquant sur son titre.

=== Filtrage

La détection de concepts fonctionne en ignorant les mots extrêmement courants (une liste de *mots vides*) pour que la vue fasse remonter de vraies idées. Le panneau Filtrage rend ce filtrage visible et réversible, et vous laisse aussi tenir des notes entières à l'écart de l'analyse :

- *Termes exclus* sont des mots qui reviennent comme un concept, mais qui ont été retenus comme mots vides. Chacun est étiqueté « votre liste » ou « intégrée ». Vous pouvez *Récupérer* un mot intégré (pour qu'il soit traité comme significatif et aussi reconnu par le correcteur orthographique) ou *Retirer* un mot que vous avez ajouté vous-même.
- *Mots vides* vous laisse ajouter votre propre mot à ignorer à l'aide de la boîte « Mot à ignorer… », ou ouvrir la liste complète pour la modifier directement. Vous pouvez aussi ajouter un mot vide directement depuis le graphe en faisant un clic droit sur un concept émergent.
- *Notes exclues* tient des notes entières hors du portrait : des templates, des dépôts de référence importés, ou tout ce dont vous ne voulez pas que les suggestions soient tirées. Ajoutez une règle par étiquette (*Exclure les notes avec l'étiquette…*) ou une règle de propriété (*Ajouter une règle de propriété…*, le même genre de rangée que vous utilisez dans un filtre de #wikilink("2 - Collections", display: "collection")). Une note correspondant à _n'importe quelle_ règle est écartée de tous les calculs de la Vue mycélienne pour cette boîte de notes, et une ligne sous les règles vous indique combien sont touchées (« 3 notes sur 120 sont actuellement exclues. »). Si vous ouvrez la vue sur une note exclue, cette note est tout de même incluse comme ancre et un avis vous le dit ; les autres notes exclues restent à l'écart.

Après chaque changement, la vue se rafraîchit.

#callout("warning")[
Si vous modifiez les fichiers de mots vides ou de dictionnaire en dehors d'InkyCap, vos changements prennent effet la *prochaine fois que la Vue mycélienne se charge*. Il n'y a pas de surveillance de fichier en direct. Recalculez simplement, ou rouvrez la vue, pour les prendre en compte.
]

#callout("tip", title: "Détails techniques")[
L'analyse est de la linguistique de corpus. Le moteur effectue un parcours en largeur (BFS) du graphe de liens wiki jusqu'à la profondeur choisie, puis élargit le voisinage avec les notes les plus sémantiquement similaires (similarité cosinus sur des vecteurs TF-IDF par document). Le pointage des termes mêle la PMI normalisée sur les paires de mots, la moyenne TF-IDF, un ratio de présence _pondéré par l'ancre_ (les notes plus proches de votre ancre comptent davantage, ce qui explique pourquoi des ancres différentes donnent des suggestions différentes), la _concentration_ (la part de l'usage d'un terme qui se trouve dans des notes proches de l'ancre plutôt que dans toute la boîte de notes) et la _spécificité_ (la rareté de ses mots dans votre boîte de notes), avec des bonus pour les expressions à plusieurs mots ; une passe finale de diversité répartit les suggestions à travers le voisinage au lieu de laisser une seule grappe dense (comme un passage copié dans deux notes) les fournir toutes. Les noms de pages existantes sont résolus à partir du radical de fichier de chaque note, de sa propriété `title` et de ses alias, c'est ainsi que le moteur distingue un _lien latent_ (la page existe) d'un _concept émergent_ (pas encore de page). L'ajustement par boîte de notes vit dans des fichiers en texte brut sous `.inkycap/` : `mycelial-stopwords.txt` pour les mots vides, `dictionary.txt` pour les termes récupérés ou forcés à l'inclusion, `mycelial-exclusions.yaml` pour les règles d'exclusion de notes (une liste d'expressions de filtre de style collection, dont n'importe laquelle exclut une note), et `mycelial-hub-exclusions.txt` pour les pages masquées de la liste des pages peu développées.
]

== Quel est l'avantage de la Vue mycélienne?

La plupart des applications de prise de notes ne vous montrent que les connexions que vous avez faites volontairement. La Vue mycélienne renverse cette approche : elle lit plutôt ce que vous avez déjà écrit et signale les fils que vous auriez pu manquer, une idée à demi mémorisée qui ne cesse de refaire surface, deux notes qui tournent autour du même sujet sans jamais se toucher, un concept prêt à devenir une page. Elle vise à vous aider à faire mûrir un tas de notes en idées et en écrits plus aboutis, ainsi qu'à prendre des décisions sur les sujets que vous devez creuser davantage. Voir aussi #wikilink("5 - Étiquettes") et #wikilink("4 - Liens et rétroliens") pour d'autres façons dont ces outils peuvent vous aider.

== Pages connexes

- #wikilink("4 - Liens et rétroliens")
- #wikilink("5 - Étiquettes")
- #wikilink("1 - L'interface InkyCap")
