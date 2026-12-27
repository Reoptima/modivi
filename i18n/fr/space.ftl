# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

space-title = Espace disque
space-tile = Combien prennent tes mondes, tes mods et leurs caches, et ce qu'on peut libérer.
space-about = Ce qui prend de la place dans le dossier du jeu, et ce qu'on peut en retirer sans rien perdre.
space-counted = Compté { $when }
space-counting = Je compte…
space-again = Recompter
    .tip = Relire tous les dossiers, pas seulement ceux où quelque chose a changé
space-first = Je compte ce qui prend combien. Pas besoin d'attendre : ça se fait en arrière-plan.
space-folder = Dossier du jeu – { $size }
space-everything = Avec les jeux des autres launchers – { $size }
space-reveal = Montrer dans le dossier

space-group-worlds = Mondes
space-group-caches = Caches et données des mods
space-group-build = Mods, packs de ressources et réglages
space-group-game = Fichiers du jeu et du launcher
space-group-yours = Captures, cartes et enregistrements
space-group-logs = Journaux et rapports de plantage
space-group-modivi = Données de Modivi
space-group-other = Autre

space-label-needed = nécessaire au jeu
    .tip = Sans ça, le jeu ou les mods ne démarrent pas.
space-label-regen = se recrée tout seul
    .tip = Le mod ou le programme le recrée quand il en a besoin. C'est le mod lui-même qui le dit.
space-label-leftover = reste d'un mod retiré
    .tip = Le mod qui en a besoin n'est plus dans ce jeu.
space-label-old = ancien
    .tip = De vieux fichiers qui ne servent plus.
space-label-yours = à toi
    .tip = Mondes, captures et cartes. Ils ne reviennent pas tout seuls, c'est pourquoi ils ne sont pas dans « { space-free-title } ».

space-what-world =
    .tip = Le monde sans les caches des mods : terrain, joueurs, objets. Clique sur « Détails » pour voir ce qu'il contient.
space-what-mods = Mods
    .tip = Le dossier mods : les mods de ce jeu.
space-what-packs = Packs de ressources
    .tip = Le dossier resourcepacks.
space-what-shaders = Shaders
    .tip = Le dossier shaderpacks.
space-what-config = Réglages des mods
    .tip = Le dossier config : les réglages des mods.
space-what-versions = Versions du jeu
    .tip = Le jeu lui-même, pour chaque version installée par le launcher.
space-what-libraries = Bibliothèques
    .tip = Des parties du jeu et du chargeur de mods que le launcher télécharge.
space-what-assets = Sons et langues du jeu
    .tip = Le dossier assets : sons, musique et langues de toutes les versions du jeu. Le launcher les télécharge.
space-what-runtime = Java pour le jeu
    .tip = Le Java que le launcher a téléchargé pour lancer le jeu.
space-what-launcher = Fichiers du launcher
    .tip = Journaux, réglages et fichiers temporaires du launcher Minecraft lui-même (bin, webcache2). On ne sait pas lesquels se recréent tout seuls.
space-what-screenshots = Captures d'écran
    .tip = Les images que tu as prises dans le jeu (F2).
space-what-xaero-map = Carte de Xaero's World Map
    .tip = La carte des endroits où tu es allé, dans tes mondes et sur les serveurs. Ce n'est pas un cache : elle ne revient pas toute seule.
space-what-xaero-points = Repères de Xaero's Minimap
    .tip = Les repères sur la minicarte : maison, mine, portails.
space-what-journeymap = Carte de JourneyMap
    .tip = La carte des endroits où tu es allé, avec ses repères. Elle ne revient pas toute seule.
space-what-logs = Journaux du jeu
    .tip = Ce que le jeu a écrit sur lui-même au dernier lancement.
space-what-old-logs = Anciens journaux du jeu
    .tip = Les journaux compressés des lancements précédents (fichiers .log.gz).
    .after = Les journaux des lancements précédents partent. Le jeu écrit les nouveaux tout seul.
space-what-crashes = Rapports de plantage
    .tip = Les 10 derniers rapports : ils montrent pourquoi le jeu s'est fermé.
space-what-old-crashes = Anciens rapports de plantage
    .tip = Tous les rapports de plantage sauf les 10 derniers.
    .after = Les 10 derniers rapports restent.
space-what-backups = Copies pour « { history-title } »
    .tip = Modivi met ici les fichiers remplacés et retirés, pour que chaque changement puisse être annulé.
space-what-old-backups = Copies de plus d'un mois
    .tip = Les copies de fichiers des changements faits il y a plus d'un mois.
    .after = Ces changements ne pourront plus être annulés dans « { history-title } ».
space-what-icons = Icônes des mods
    .tip = Une réserve d'images pour la liste des mods.
    .after = Les icônes seront téléchargées à nouveau quand il le faudra.
space-what-modivi = Le reste de Modivi
    .tip = Ce que Modivi retient des mods et des mondes, pour vérifier plus vite.
space-what-voxy = Voxy : terrain lointain
    .tip = Voxy garde ici le terrain lointain de ce monde, pour le dessiner bien au-delà de la distance d'affichage normale.
    .after = Voxy le recrée tout seul : autour de toi pendant que tu joues, et tout le monde d'un coup avec la commande /voxy import current dans ce monde.
space-what-voxy-servers = Voxy : terrain lointain des serveurs
    .tip = Voxy garde ici le terrain lointain des serveurs où tu as joué.
    .after = Le terrain lointain des serveurs part. Il revient quand tu y rejoues.
space-what-vss = { $name } : réserve de terrain
    .tip = Le mod prépare ici du terrain lointain à l'avance, pour l'afficher plus vite. Le mod dit lui-même que ce sont des données dérivées, toujours sûres à supprimer.
    .after = Le mod recrée la réserve quand il en a besoin.
space-what-vss-client = { $name } : données du mod
    .tip = Ce que le mod a téléchargé des serveurs, et ses propres fichiers de travail.
space-what-dh = Distant Horizons : terrain lointain
    .tip = Distant Horizons garde ici le terrain lointain de ce monde.
    .after = Si Distant Horizons est dans le jeu, il le recrée tout seul.
space-what-dh-servers = Distant Horizons : terrain lointain des serveurs
    .tip = Distant Horizons garde ici le terrain lointain des serveurs où tu as joué.
    .after = Le terrain lointain des serveurs part. Il revient là où tu retournes.
space-what-bobby = Bobby : terrain des serveurs
    .tip = Bobby retient le terrain qu'un serveur a envoyé, pour voir plus loin que le serveur ne le permet.
    .after = Le terrain retenu part. Bobby le retient à nouveau quand tu y joues.
space-what-fabric = Fabric : copies des mods imbriqués
    .tip = À chaque lancement, Fabric met ici les mods rangés dans d'autres mods. Les anciennes copies restent.
    .after = Fabric remet les copies nécessaires au prochain lancement du jeu.
space-what-mixin = Mixin : copies de débogage
    .tip = Des copies du code modifié du jeu, pour chercher les bugs. Mixin les efface lui-même à chaque lancement.
    .after = Rien n'est perdu : ce ne sont que des copies de débogage.
space-what-recordings = { $name } : enregistrements
    .tip = Des enregistrements du jeu ou des voix que tu as faits. Ils ne reviennent pas tout seuls, c'est pourquoi Modivi ne propose jamais de les supprimer.
space-what-replay-cache = ReplayMod : fichiers pour regarder
    .tip = ReplayMod prépare ici les enregistrements pour les regarder, et il les efface tout seul au bout d'une semaine.
    .after = ReplayMod les prépare de nouveau quand tu ouvres un enregistrement.
space-what-world-backups = Copies des mondes
    .tip = Des copies de mondes faites par le jeu ou par un mod de copies. Si un monde a un problème, on peut le récupérer depuis une copie. Celles qui sont en trop peuvent être supprimées.
space-what-web-map = { $name } : carte pour le navigateur
    .tip = Des images de la carte du monde que le mod dessine pour la voir dans un navigateur. Le mod les redessine tout seul, mais cela peut prendre des heures, c'est pourquoi Modivi ne propose pas de les supprimer.
space-what-voxelmap = Carte de VoxelMap
    .tip = La carte des endroits où tu es allé sur les serveurs. Elle ne revient pas toute seule.
space-what-schematics = Plans de constructions
    .tip = Les plans de constructions de Litematica et de Create. Ils sont à toi : ils ne reviennent pas tout seuls.
space-what-farsight = Farsight : terrain des serveurs
    .tip = Farsight retient le terrain qu'un serveur a envoyé, pour voir plus loin.
    .after = Le terrain retenu disparaît. Farsight le retiendra de nouveau quand tu joueras là-bas.
space-what-essential =
    .tip = Les fichiers du mod Essential : surtout ce qu'il a téléchargé, mais ils contiennent aussi sa connexion aux comptes. Modivi n'y touche pas.
space-what-block-log = Journal des blocs modifiés
    .tip = Ledger note qui a posé ou cassé quel bloc, pour pouvoir l'annuler. Le journal ne revient pas tout seul.
space-what-other =
    .tip = Modivi ne connaît pas ce dossier. Sa taille est affichée ; ce qu'il contient, mieux vaut le regarder toi-même.
space-what-loose = Fichiers dans le dossier du jeu
    .tip = Les options du jeu (options.txt), la liste des serveurs et d'autres fichiers posés dans le dossier du jeu.
space-what-terrain = Terrain : { $dim }
    .tip = Blocs, créatures et constructions. C'est le monde lui-même.
space-what-players = Joueurs
    .tip = Objets, progrès et statistiques des joueurs de ce monde.
space-what-world-data = Données du monde
    .tip = Cartes, raids, données des mods et tout ce que le monde garde sur lui-même.
space-what-datapacks = Packs de données
    .tip = Les packs de données de ce monde.
space-what-world-rest = Le reste
    .tip = Les autres fichiers du monde : son image, ses réglages et des dossiers de mods.
space-after-leftover = Le mod qui en avait besoin n'est pas dans le jeu. Si tu le réinstalles, il le recrée.
space-dim-overworld = Surface
space-dim-nether = Nether
space-dim-end = L'End
space-in-world = dans le monde « { $name } »
space-in-world-full = { $what } dans le monde « { $name } »
space-world-open = Détails
    .tip = Ouvrir la fenêtre du monde : ce qui y prend de la place et ce qu'on peut libérer

space-free-title = On peut libérer
space-free-hint = Seulement ce qui se recrée tout seul, ce que des mods retirés ont laissé, et l'ancien. Coche ce qu'il faut retirer.
space-free-button = Libérer { $size }
space-free-none = Rien à libérer : pas de caches qui se recréent tout seuls, pas de restes de mods retirés, pas de vieux fichiers.

space-ask = Supprimer { $size } pour de bon ?
    .text = Ça n'ira pas dans « { history-title } » : impossible d'annuler.
space-ask-go = { common-delete-forever }
space-ask-wait = Attends quelques secondes et regarde ce qui va partir
space-ask-game = Ferme d'abord le jeu
    .text = Tant que le jeu est ouvert, ces fichiers sont utilisés. Le bouton s'active dès que le jeu est fermé.
space-ask-setting = Changer un réglage de { $name } ?
    .text = L'ancien fichier de réglages est gardé dans « { history-title } » : on pourra le remettre.
    .ok = Changer
space-ask-row = { $setting } : { $then }
space-ask-was = En ce moment : { $was }
space-freed = { $size } libérés
space-locked = Ça n'a pas marché : les fichiers à supprimer sont utilisés. Ferme le jeu et réessaie.
space-not-batch = Ce n'est pas une copie de « { history-title } » : je ne le supprime pas.

space-hint-land = { $name } crée du nouveau terrain jusqu'à { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } autour du joueur. Le terrain de ces mondes prend déjà { $size }.
    .more = Le mod le dit lui-même dans ses réglages : les fichiers du monde grossissent ainsi. Le terrain déjà créé reste, quoi que tu choisisses.
space-hint-store = { $name } garde une réserve de terrain lointain sans limite : { $size } en ce moment.
    .more = Le mod dit qu'une telle réserve peut être aussi grande que le monde lui-même. C'est du terrain lointain déjà prêt : tu peux le supprimer plus haut, et le mod le refait.
space-hint-store-cap = { $name } garde une réserve de terrain lointain jusqu'à { $cap } : { $size } en ce moment.
space-hint-gen = { $name } construit l'image lointaine de Voxy jusqu'à { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } autour du joueur. L'image de Voxy prend déjà { $size } dans tous les mondes.
    .more = Il ne crée pas de [chunks](term-chunk) du monde pour ça, c'est le mod qui le dit : seul le dossier de Voxy grossit.
    .ticket = Il la construit avec les [chunks](term-chunk) normaux du jeu, mais ne les enregistre pas dans le monde : seul le dossier de Voxy grossit.
space-hint-detail = { $name } construit un anneau détaillé de terrain lointain large de { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    }. L'image de Voxy prend déjà { $size } dans tous les mondes.
    .more = Le mod dit qu'un tel anneau peut prendre plusieurs gigaoctets pour chaque tranche de 100 [chunks](term-chunk) de largeur.
space-hint-set = Mettre : { $value }
space-hint-tune = Ouvrir les réglages du mod
    .tip = Trouver ce réglage parmi tous les réglages du mod
space-hint-file = Montrer le fichier de réglages
space-value-chunks = { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
space-value-land-off = Ne pas créer
space-value-store-off = Désactiver la réserve
space-value-gen-off = Ne pas construire
space-value-ring-off = Sans anneau
space-value-unlimited = Sans limite
space-value-cap = Jusqu'à { $size }
space-gb = { $n } Go
space-value-now = { $value }, en ce moment
space-about-now = C'est comme ça en ce moment.
space-about-land-off = Aucun nouveau terrain ne sera créé. Au loin, { $name } montrera seulement le terrain qui existe déjà dans le monde.
space-about-land = Le terrain sera créé jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    } autour, soit { $blocks } { $blocks ->
        [one] bloc
       *[other] blocs
    } dans chaque direction.
space-about-gen = L'image sera construite jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    } autour, soit { $blocks } { $blocks ->
        [one] bloc
       *[other] blocs
    } dans chaque direction.
space-about-less = La surface est { $k } fois plus petite qu'en ce moment : il y aura moins de place utilisée.
space-about-more = La surface est { $k } fois plus grande qu'en ce moment : il y aura plus de place utilisée.
space-about-bit-less = La surface est un peu plus petite qu'en ce moment.
space-about-bit-more = La surface est un peu plus grande qu'en ce moment.
space-about-voxy-same = Autant que Voxy en dessine.
space-about-voxy-far = Voxy ne dessine que jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    } : ce qui est plus loin prendra de la place, mais ne sera pas vu.
space-about-default = C'est ce que le mod met lui-même quand on vient de l'installer.
space-about-gen-off = Voxygen ne construira rien. Au loin, il n'y aura que ce que tu as vu toi-même.
space-about-gen-off-vss = Voxygen ne construira rien. Au loin, il y aura ce que tu as vu toi-même et ce que { $name } a envoyé.
space-about-store-off = Le mod arrêtera de garder une réserve et préparera le terrain lointain à chaque fois. La réserve déjà faite reste sur le disque jusqu'à ce que tu la supprimes.
space-about-unlimited = La réserve grossit sans limite : le mod dit qu'elle peut être aussi grande que le monde lui-même.
space-about-cap = Le mod gardera au plus { $size } de terrain lointain prêt, et préparera le reste de nouveau quand il en faudra. C'est du travail en plus pour l'ordinateur.
space-about-cap-slow = Le mod retire le surplus peu à peu, pas tout de suite. Pour libérer la place tout de suite, supprime la réserve plus haut : le mod la refait, mais pas plus grande que ça.
space-about-detail-off = Sans anneau détaillé : juste après le rayon commence l'horizon grossier.
space-about-detail = Un anneau détaillé large de { $n } { $n ->
        [one] chunk
       *[other] chunks
    }.
space-about-narrower = Il est plus étroit qu'en ce moment : il prendra moins de place.
space-about-wider = Il est plus large qu'en ce moment : il prendra plus de place.
space-knob-land = Rayon de { $name }
space-knob-store = Réserve de { $name }
space-knob-gen = Rayon de { $name }
space-knob-detail = Anneau détaillé de { $name }
space-far-title = Comment fonctionne le terrain lointain
space-far-you = Toi
space-far-view = La distance d'affichage normale du jeu
    .line = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. C'est le vrai monde, le jeu le dessine lui-même.
space-far-voxy = Image lointaine de Voxy
    .line = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Ce n'est qu'une image : le monde lui-même ne change pas.
space-far-vss-make = { $name } crée du vrai terrain
    .line = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Ce sont de nouveaux chunks du monde : ses fichiers grossissent à cause d'eux.
space-far-vss-send = { $name } envoie du terrain lointain
    .line = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, seulement le terrain qui existe déjà dans le monde.
space-far-gen = { $name } construit une image pour Voxy
    .line = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Aucun chunk du monde n'est créé pour ça.
    .ticket = Jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, avec les chunks normaux, mais ils ne sont pas enregistrés dans le monde.
space-far-scale = Les cercles ne sont pas à l'échelle : sinon la distance d'affichage normale serait un point.
space-why-title = Ce que sont ces fichiers et ce qui se passe si on les supprime
space-why-land = Terrain du monde – { $size }
    .what = C'est le monde lui-même : tout ce que tu as vu et construit.
    .vss = { $name } y ajoute aussi le nouveau terrain qu'il crée au loin, jusqu'à { $n } { $n ->
        [one] chunk
       *[other] chunks
    } autour.
    .after = Modivi ne propose pas de le supprimer : c'est à toi.
space-why-voxy = Image lointaine de Voxy – { $size }
    .what = Une image du monde au loin, pour voir loin. Le monde lui-même n'y change pas.
    .after = Si tu la supprimes, le monde reste comme avant. Près de toi, Voxy refait l'image pendant que tu joues.
    .vss = Pour que { $name } renvoie le terrain lointain, ses réglages (dans les réglages vidéo) ont un bouton « Re-download Terrain ».
    .gen = { $name } refait sa part tout seul : Modivi retire aussi sa liste de ce qui est déjà construit.
space-why-store = Réserve de { $name } – { $size }
    .what = Du terrain lointain déjà prêt, pour l'envoyer plus vite à Voxy. Le monde lui-même ne change pas à cause de lui.
    .after = Si tu la supprimes, le monde et l'image de Voxy restent comme avant. Le mod refait la réserve quand il renverra du terrain.
space-why-dh = Distant Horizons – { $size }
    .what = Une image du monde au loin pour Distant Horizons. Le monde lui-même n'y change pas.
    .after = Si tu la supprimes, le monde reste comme avant, et Distant Horizons refait l'image.
space-why-trim = L'élagage et ces fichiers
    .text = L'élagage retire seulement les chunks du monde où presque personne n'est allé. Les images lointaines et les réserves des mods sont des fichiers à part : l'élagage n'y touche pas, et tout reste visible au loin.
    .vss = Mais le terrain créé par { $name } est fait de vrais chunks : l'élagage peut les retirer, et le mod les recrée tant que la création est activée et que le rayon est le même. Alors diminue d'abord le rayon plus haut.

space-home = On peut libérer { $size } : caches des mods et vieux fichiers.

space-big = Les plus gros mods et packs
    .hint = Si tu n'as pas besoin de l'un d'eux, ouvre-le et clique sur « { pages-remove } ».

space-others = Autres launchers
    .about = Leurs jeux sont dans leurs propres dossiers. Pour voir un jeu en détail, ouvre-le ici.
space-others-shared = Fichiers communs : versions du jeu, bibliothèques, Java
space-others-shown = ouvert maintenant
space-others-open = Ouvrir
    .tip = Afficher ce jeu dans Modivi
space-official = Launcher officiel

space-world-total = Le monde prend { $size }
space-world-caches = dont caches des mods – { $size }
space-what-downloads = Téléchargements inachevés
    .tip = Morceaux de fichiers dont le téléchargement s'est coupé. Si on réessaie, Modivi reprend à partir d'eux.
    .after = Si ce téléchargement est réessayé, il recommence depuis le début.
