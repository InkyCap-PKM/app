#import "/.inkycap/notebox.typ": *
#set text(lang: "fr", region: "CA")

#note(
  title: "Installer InkyCap",
  description: "Comment télécharger, installer et mettre à jour InkyCap sous Linux, macOS et Windows, y compris le vérificateur de mises à jour intégré et respectueux de la vie privée.",
  tags: ("documentation",),
)

= Installer InkyCap

InkyCap est une application de bureau que vous installez sur votre propre ordinateur. Par défaut, tout ce que vous écrivez reste sur votre machine (à moins que vous ne choisissiez explicitement de le partager à l'extérieur).

== Installer selon votre plateforme

InkyCap vise à fonctionner sous Linux, macOS et Windows. Le fichier que vous téléchargez dépend de votre système.

=== Où télécharger

La page de téléchargement, à #link("https://inkycap.org/download")[inkycap.org/download], offre la version courante pour chaque plateforme. Les versions sont aussi listées sur la page des versions du projet, à #link("https://codefloe.com/InkyCap/app/releases")[codefloe.com/InkyCap/app/releases].

#callout("note")[Le projet est passé de Codeberg à CodeFloe en septembre 2026. L'ancien dépôt Codeberg est archivé et en lecture seule ; il conserve toutes les versions jusqu'à la 26.9.4, mais les versions plus récentes n'apparaissent que sur CodeFloe. ]

=== Linux

Sous Linux, vous aurez le choix entre plusieurs formats de package :

- Un package *.deb*, pour les systèmes basés sur Debian et Ubuntu, installé au moyen de vos outils de package habituels.
- Un package *.rpm*, pour les systèmes basés sur Fedora et openSUSE.
- Un bundle *Flatpak*, qui fonctionne sur la plupart des distributions. Vous installez directement le fichier `.flatpak` téléchargé (il n'est pas sur Flathub) ; il apparaît ensuite dans votre menu d'applications.
- Une *AppImage*, un fichier unique qui contient tout ce dont InkyCap a besoin et qui fonctionne sur presque toutes les distributions, y compris celles que les autres formats ne couvrent pas, comme Arch ou Alpine. Rien n'est installé : rendez le fichier exécutable (dans les propriétés du fichier de votre gestionnaire de fichiers, ou avec `chmod +x`), puis ouvrez-le.

Le `.deb`, le `.rpm` et l'AppImage sont offerts pour x86_64 (la plupart des PC) et pour les ordinateurs ARM ; le Flatpak est offert pour x86_64. Le `.deb`, le `.rpm` et le Flatpak passent par les outils de package de votre système, et les quatre formats suivent l'apparence native de votre bureau. Sauf avec le Flatpak, InkyCap peut se mettre à jour lui-même ; voyez « Comment fonctionnent les mises à jour » ci-dessous.

#callout("note", title: "Pour les utilisatrices et utilisateurs de Typst")[Le package `.deb` installe le serveur de langage embarqué d'InkyCap sous le nom `inkycap-tinymist`, de sorte qu'il n'entre jamais en conflit avec un Tinymist que vous auriez installé séparément. Le Flatpak est bâti sur l'environnement d'exécution GNOME 51. ]

=== macOS

Sous macOS, vous téléchargerez une image disque `.dmg`, l'ouvrirez et glisserez InkyCap dans votre dossier Applications, comme vous le feriez avec la plupart des logiciels Mac. Il existe des builds distincts pour les Mac à puce Apple et les Mac Intel ; choisissez celui qui correspond à votre ordinateur.

#callout("important")[Les builds macOS d'InkyCap ne sont pas signés ni notariés par Apple. La première fois que vous ouvrirez InkyCap, macOS vous avertira qu'il provient d'un « développeur non identifié ». C'est normal. Pour l'ouvrir malgré tout, faites un clic droit (ou un clic avec la touche Contrôle) sur l'application dans votre dossier Applications et choisissez *Ouvrir* ; vous n'avez à le faire qu'une seule fois. Ne faites cela que pour un logiciel auquel vous faites confiance et que vous avez téléchargé depuis inkycap.org.]

=== Windows

Sous Windows, vous avez le choix entre un programme d'installation `-setup.exe`, qui vous guide à travers les étapes à l'écran, et un package `.msi`, qui convient aux organisations qui installent les logiciels de façon centralisée. Dans les deux cas, une fois installé, InkyCap se comporte comme les autres applications Windows. Voyez ci-dessous comment fonctionnent les mises à jour.

== Ouvrir InkyCap pour la première fois

Après l'installation, lancez InkyCap comme vous lancez n'importe quelle autre application (depuis votre menu d'applications, le Launchpad ou le menu Démarrer). La première chose que vous voudrez faire est de le pointer vers un dossier pour vos notes (votre « boîte de notes »).

InkyCap démarre dans la langue de votre ordinateur s'il en a une traduction, et en anglais sinon. Le menu au globe, en haut à droite de cette première fenêtre, vous permet de choisir une autre langue avant de commencer ; vous pourrez la changer plus tard sous *Langue* dans #wikilink("2 - Paramètres"). La langue choisie détermine aussi celle des dates et de la typographie de vos nouvelles notes.

Pour une visite guidée de cette première séance (créer une boîte de notes, écrire votre première note et vous repérer), allez directement à #wikilink("4 - Démarrage rapide"). Si vous préférez d'abord comprendre plus en profondeur la notion de boîte de notes, voyez #wikilink("3 - Configurer votre boîte de notes").

== Comment fonctionnent les mises à jour

InkyCap peut vous indiquer lorsqu'une version plus récente est disponible et, pour la plupart des façons de l'installer, installer cette version pour vous. InkyCap est conçu pour respecter votre vie privée : *InkyCap ne contacte pas le réseau à moins que vous ne le lui demandiez*, et il n'installe jamais rien avant que vous cliquiez pour le faire.

Vous trouverez tout ce qui touche aux mises à jour dans #wikilink("2 - Paramètres"), sous les sections *Vue d'ensemble* et *Comportement*.

=== Vérifier manuellement

1. Ouvrez #wikilink("2 - Paramètres") et allez à la section *Vue d'ensemble*.
2. Trouvez la rubrique *Mises à jour du logiciel* et cliquez sur *Rechercher des mises à jour*.
3. InkyCap se connecte une seule fois pour voir s'il existe une version plus récente, puis vous le rapporte.

Si vous êtes à jour, vous verrez « Vous utilisez la dernière version. »

=== Quand une nouvelle version est disponible

S'il existe quelque chose de plus récent, InkyCap indique « La version X est disponible. » et propose ces boutons :

- *Mettre à jour* télécharge la nouvelle version et l'installe pour vous (voyez ci-dessous). Ce bouton n'apparaît que si votre copie d'InkyCap peut se mettre à jour elle-même.
- *Télécharger* ouvre la page de téléchargement d'inkycap.org dans votre navigateur, pour que vous installiez la nouvelle version vous-même. Ce bouton est toujours offert.
- *Voir les versions* ouvre la page des versions sur CodeFloe, où vous pouvez lire ce qui a changé.
- *Vérifier de nouveau* répète la vérification.

Lorsque *Mettre à jour* n'est pas offert, le message indique plutôt « La version X est disponible au téléchargement. »

=== Mettre à jour depuis InkyCap

*Mettre à jour* fonctionne pour les copies installées à partir des téléchargements d'InkyCap : le `.deb`, le `.rpm` ou l'AppImage sous Linux, le `-setup.exe` ou le `.msi` sous Windows, et l'application du `.dmg` sous macOS.

1. Cliquez sur *Mettre à jour*. InkyCap télécharge la nouvelle version et affiche sa progression.
2. InkyCap vérifie que le téléchargement provient bien du projet InkyCap. Chaque version est signée, et un téléchargement dont la signature ne correspond pas est refusé.
3. InkyCap enregistre vos notes ouvertes et installe la nouvelle version :
  - Pour le `.deb` ou le `.rpm`, votre système vous demande votre mot de passe, comme pour l'installation de tout logiciel.
  - Pour l'AppImage, le fichier est remplacé par la nouvelle version, sans mot de passe. Cela fonctionne lorsque l'AppImage se trouve dans un dossier que vous pouvez modifier, par exemple dans votre dossier personnel ; sinon, *Mettre à jour* n'est pas offert.
  - Sous Windows, le programme d'installation s'exécute, ferme InkyCap et le rouvre une fois terminé.
  - Sous macOS, l'application de votre dossier Applications est remplacée.
4. Cliquez sur *Redémarrer maintenant* pour commencer à utiliser la nouvelle version. (Sous Windows, InkyCap a déjà redémarré.)

Si quelque chose tourne mal en cours de route, par exemple une connexion perdue ou une demande de mot de passe annulée, rien n'est modifié : votre version actuelle continue de fonctionner, et vous pouvez utiliser *Télécharger* à la place.

Deux types d'installation se mettent à jour à la main, avec *Télécharger* :

- *Le Flatpak.* Un Flatpak installé à partir d'un fichier téléchargé ne peut pas se mettre à jour lui-même ; InkyCap l'indique à côté des boutons. Téléchargez le nouveau fichier `.flatpak` et installez-le de la même façon que le premier.
- *Les copies qu'InkyCap n'a pas installées lui-même*, comme un package préparé par votre distribution Linux ou sa communauté, ou une copie compilée à partir du code source. Mettez-les à jour de la même façon que vous les avez installées.

#callout("note")[
  La vérification lit un fichier sur inkycap.org qui indique le numéro de la dernière version, et *Mettre à jour* télécharge la nouvelle version depuis la page des versions d'InkyCap. Ni l'une ni l'autre n'envoie d'information sur vous, votre ordinateur ou votre boîte de notes.
]

=== Vérifier automatiquement au démarrage

Si vous voulez qu'InkyCap cherche les mises à jour de lui-même, vous pouvez l'activer :

1. Ouvrez #wikilink("2 - Paramètres") et allez à la section *Comportement*.
2. Sous *Mises à jour du logiciel*, activez *Rechercher des mises à jour au démarrage*.

Cette option est *désactivée par défaut*. Activée, InkyCap vérifie une fois peu après le lancement et affiche un petit message si quelque chose de plus récent est disponible. Il y a aussi une option *Inclure les versions de développement (bêta)* (également désactivée par défaut) si vous voulez être informé des versions préliminaires.

== Si InkyCap se fige à l'ouverture

Quand *Onglets précédemment ouverts* est votre comportement au démarrage (voir #wikilink("2 - Paramètres")), InkyCap rouvre vos onglets à chaque démarrage. Si l'un de ces onglets fait figer ou fermer InkyCap, la même chose se reproduirait sinon à chaque démarrage. InkyCap le surveille : s'il s'est figé ou fermé avant d'avoir fini de rouvrir vos onglets, le démarrage suivant les laisse fermés. L'onglet vide les énumère alors sous *Onglets non rouverts*, pour que vous puissiez ouvrir ceux dont vous avez besoin un à la fois, ou choisir *Tout rouvrir*.

Si InkyCap se fige, fermez-le (forcez-le à quitter s'il ne se ferme pas normalement) et relancez-le. S'il s'est figé après que vous avez ouvert quelque chose en cours de journée plutôt qu'au démarrage, il peut se figer une fois de plus au démarrage suivant avant de laisser les onglets fermés ; fermez-le et relancez-le une fois de plus.

Vous pouvez aussi lancer InkyCap sans rouvrir aucun onglet, en ajoutant `--no-restore` au lancement :

- *Linux* : dans un terminal, exécutez `inkycap --no-restore`. Pour le Flatpak, exécutez `flatpak run org.inkycap.editor --no-restore` ; pour l'AppImage, exécutez le fichier AppImage suivi de `--no-restore`.
- *macOS* : dans Terminal, exécutez `open -a InkyCap --args --no-restore`.
- *Windows* : appuyez sur *Windows+R* et exécutez le programme d'InkyCap suivi de `--no-restore`, par exemple `"%LOCALAPPDATA%\InkyCap\InkyCap.exe" --no-restore` pour une copie installée avec le `-setup.exe`, ou `"C:\Program Files\InkyCap\InkyCap.exe" --no-restore` pour une copie installée avec le `.msi`.

InkyCap ne doit pas déjà être en cours d'exécution pour que cela fonctionne. Vos onglets sont alors énumérés sous *Onglets non rouverts*, comme ci-dessus.

== Savoir quelle version vous utilisez

Pour voir votre version actuelle, ouvrez #wikilink("2 - Paramètres") et regardez la section *Vue d'ensemble*, où le numéro de version est affiché. Les numéros de version d'InkyCap ont trois parties, `année.mois.version` (par exemple, 26.9.10 est la dixième version de septembre 2026). Le dernier nombre vous indique quel type de build vous avez : les nombres pairs sont des versions stables et les nombres impairs sont des builds de développement. Si vous utilisez une version de développement, vous verrez aussi un petit badge *Version de développement* à côté du numéro, de sorte que vous savez toujours si vous êtes sur une copie stable ou préliminaire.

== Obtenir de l'aide

La section *Vue d'ensemble* de #wikilink("2 - Paramètres") inclut aussi une rubrique *Aide* avec un lien vers la documentation d'InkyCap. C'est un bon endroit où revenir chaque fois que vous voulez en apprendre davantage sur une fonctionnalité.

Vous pouvez atteindre le même manuel de n'importe où dans l'application : appuyez sur *F1* (ou cliquez sur le bouton *Aide* de la barre d'outils verticale) pour ouvrir le panneau d'aide, qui offre en haut un bouton *Documentation InkyCap* et un bouton *Documentation Typst*. Le panneau lui-même liste tous les raccourcis clavier et un aide-mémoire du balisage Typst ; voyez #wikilink("1 - L'interface InkyCap") pour en faire le tour.

== Pages connexes

- #wikilink("4 - Démarrage rapide")
- #wikilink("3 - Configurer votre boîte de notes")
- #wikilink("2 - Paramètres")
- #wikilink("1 - Prise en main")
- #wikilink("1 - L'interface InkyCap")
