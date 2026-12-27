server-title = Vérifier un serveur

server-about = J'interroge les serveurs de ta liste dans le jeu (« Multijoueur ») et celui dont tu tapes l'adresse, comme le jeu lui-même les interroge. Et seulement tant que cette fenêtre est ouverte.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Adresse du serveur
    .hint = Adresse du serveur : play.example.org ou 192.168.1.5
    .check = Vérifier

server-empty = Il n'y a pas encore de serveurs dans le jeu.

server-empty-how = Tape une adresse au-dessus ou ajoute le serveur dans le jeu lui-même : clique sur « Multijoueur », puis sur « Nouveau serveur ». Ensuite, clique ici sur « { common-check-again } ».

server-asking = J'interroge le serveur…

server-again = { common-check-again }
    .tip = Interroger à nouveau tous les serveurs. Je relis aussi la liste des serveurs.

server-verdict-in = Te laissera entrer

server-verdict-version = La version convient

server-verdict-maybe = Risque de te refuser

server-verdict-out = Ne te laissera pas entrer

server-verdict-gone = Ne répond pas

server-no-name = Cette adresse n'existe pas. Vérifie qu'elle est bien écrite dans le jeu.

server-closed = Le serveur ne répond pas : il est éteint, ou son adresse ou son [port](term-port) est différent.

server-silent = Il y a quelque chose à cette adresse, mais ça ne répond pas comme un serveur Minecraft.

server-same-game = Même version du jeu : { $version }.
    .named = Même version du jeu : { $version } ({ $server }).

server-other-game = Le serveur est en version { $theirs }, et toi en { $mine }. Le jeu dira « Version incompatible ! » : il te faut la même version que le serveur.
    .unnamed = Le serveur a une autre version du jeu, et toi la { $mine }. Le jeu dira « Version incompatible ! » : il te faut la même version que le serveur.

server-players = En jeu : { $online } sur { $max }.
    .only = En jeu : { $online }.
    .hidden = Le serveur ne dit pas combien de joueurs sont là.

server-players-names = En jeu : { $online } sur { $max } – { $names }.
    .only = En jeu : { $online } – { $names }.

server-full = Le serveur est plein : il te laissera entrer quand quelqu'un partira.

server-other-loader = Le serveur a des mods pour { $theirs }, et toi { $mine } : avec ces mods, impossible d'entrer.

server-mods-none = Le serveur n'a aucun mod dont le jeu a besoin aussi.

server-mods-same = Tu as tous les mods du serveur, dans les mêmes versions ({ $n }).

server-mods-missing = Il te manque des mods que le serveur a ({ $n }) : { $names }.

server-get = Installer ce qui manque ({ $n })
    .tip = Je cherche ces mods sur Modrinth, dans la même version que sur le serveur, et je te demande quoi installer.

server-get-looking = Je cherche sur Modrinth…
server-refused = La dernière fois, le serveur ne t'a pas laissé entrer : il manquait { $n } { $n ->
        [one] mod
       *[other] mods
    }
server-refused-get = Installer
    .tip = Chercher ces mods sur Modrinth pour ton jeu et demander quoi installer

server-mod-other = { $name } : sur le serveur { $theirs }, chez toi { $ours }.

server-mod-versions = Autres versions
    .tip = Toutes les versions de ce mod : tu peux installer celle du serveur.

server-mods-cut = Le serveur n'a pas envoyé toute la liste des mods : elle est trop longue. J'ai vérifié ce qui est arrivé.

server-neoforge = Le serveur tourne sous NeoForge : il ne dit pas à l'avance quels mods il a. J'ai vérifié seulement la version du jeu. La liste des mods est souvent sur le site du serveur, ou son propriétaire l'a.

server-no-mods = Le serveur ne dit pas quels mods il a : c'est le cas des serveurs ordinaires et des serveurs Fabric. J'ai vérifié seulement la version du jeu. La liste des mods est souvent sur le site du serveur, ou son propriétaire l'a.

server-ms = Réponse : { $ms } ms

server-get-title = Installer des mods pour le serveur « { $server } » ?
    .ok = Installer

server-get-note = Je prends les mods seulement sur Modrinth et je vérifie chaque fichier.

server-group-same = Tu ne les as pas – télécharger sur Modrinth la même version que sur le serveur

server-group-near = Modrinth n'a pas cette version – en installer une autre ? Le serveur risque de te refuser avec elle.
server-group-newest = Manquaient pour le serveur : la version la plus récente pour ton jeu

server-get-line = { $name } { $version }

server-near-line = { $name } : sur le serveur { $theirs }, sur Modrinth { $ours }

server-get-not-found = Introuvables sur Modrinth pour ton jeu ({ $n }) : { $names }. Demande au propriétaire du serveur où les trouver : beaucoup de serveurs ont leur propre fichier de modpack. Si tu n'as pas internet en ce moment, réessaie plus tard.

server-get-none = Je n'ai pas trouvé ces mods sur Modrinth pour ton jeu. Demande au propriétaire du serveur le fichier de son modpack.
