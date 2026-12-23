beside-way-move = Passer
    .about = Ce même jeu deviendra { $to }. Si tu changes d'avis, un bouton suffit pour revenir.
beside-way = Installer à côté
    .about = { $from } reste comme elle est, et { $to } devient une configuration à part avec son propre dossier.
beside-title = Installer Minecraft { $to } à côté ?
beside-worlds = Je copie des mondes dans le nouveau jeu
    .about = Dans { $from }, ils restent comme ils sont. Ensuite, ce sont des mondes séparés : ce que tu construis dans l'un n'apparaît pas dans l'autre.
beside-reading = Je regarde les mondes et les réglages…
beside-lost = { $count ->
        [1] Dans la copie du monde { $worlds }
       *[other] Dans les copies des mondes { $worlds }
    }, les objets de { $mods } disparaîtront : { $n ->
        [1] ce mod n'est pas encore sorti
       *[other] ces mods ne sont pas encore sortis
    } pour { $to }.
beside-takes = QUOI D'AUTRE PRENDRE DE { $from }
beside-take-own = Réglages du jeu et liste des serveurs
beside-take-mods = Réglages des mods
beside-take-packs = Packs de ressources et shaders : { $n }
beside-take-marks = Cartes, repères et schémas des mods
beside-down = à télécharger
    .about = ont une version pour { $to }
beside-keep = à copier
    .about = marcheront sans doute
beside-gone = laissés de côté
    .about = pas encore sortis pour { $to }
beside-names = { $names }.
beside-gone-names = { $names }. { $n ->
        [1] Il reste
       *[other] Ils restent
    } dans { $from }.
beside-wait = Les attendre : « { main-nav-home } » dira quand ils sortent
beside-room = Le tout prendra jusqu'à { $need }, il reste { $free } sur le disque
beside-short = Le tout prendra jusqu'à { $need }, il manque { $lack } sur le disque. Décoche ce dont tu n'as pas besoin, ou libère de la place.
beside-close-game = Avant, ferme le jeu.
beside-rest = mods et réglages
beside-carried = Tout ce qui est coché est copié depuis { $version }
beside-made = Minecraft { $to } est installé à côté de { $from }
beside-made-official = Le launcher Minecraft a maintenant la configuration « { $name } ». Il téléchargera le jeu lui-même la première fois que tu cliqueras sur « Jouer ».
beside-made-theirs = { $launcher } a maintenant l'instance « { $name } ». Il téléchargera le jeu lui-même au premier lancement.
beside-made-mods = Elle contient { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }{ $own ->
        [yes] {" "}et tes réglages du jeu.
       *[no] .
    }
beside-made-worlds = { $n ->
        [1] Le monde { $names } est copié.
       *[other] Les mondes { $names } sont copiés.
    }
beside-made-old = { $from } n'a pas changé : les mêmes mods, réglages et mondes.
beside-made-failed = { $n ->
        [one] { $n } mod n'a pas été téléchargé
       *[other] { $n } mods n'ont pas été téléchargés
    }. Tu peux reprendre dans « { queue-title } » avec « { ui-retry } ».
beside-made-gone = Pas encore sortis pour { $to } : { $names }. Le nouveau jeu ne { $n ->
        [1] l'a pas
       *[other] les a pas
    }{ $wait ->
        [yes] , « { main-nav-home } » dira quand { $n ->
            [1] il sort.
           *[other] ils sortent.
        }
       *[no] .
    }
beside-made-now = Modivi montre maintenant { $from }. Tu peux changer à tout moment : clique sur le nom du jeu dans « { main-nav-home } ».
beside-made-open = Ouvrir { $to } dans Modivi
beside-made-stay = Rester sur { $from }
beside-remove-theirs = L'instance quittera { $launcher } : ses mods, réglages et mondes partent dans les sauvegardes de Modivi. Rien n'est supprimé, tu peux la récupérer dans « { history-title } ».
beside-played = On a déjà joué là-bas dans ces mondes
    .about = Ils partiront avec le dossier. Dans { $from } restent les mondes d'avant, sans ce qui a été construit dans le nouveau jeu.
