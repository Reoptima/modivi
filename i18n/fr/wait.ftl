# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } et { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Vérifié aujourd'hui à { $time }.
        [1] Vérifié hier à { $time }.
       *[other] Vérifié le { $when }.
    }
wait-count = { $n ->
        [one] { $n } mod sur { $all } est prêt.
       *[other] { $n } mods sur { $all } sont prêts.
    }

wait-page = Attendre les mods
    .about = Coche les mods sans lesquels tu ne changeras pas de version, et « { main-nav-home } » montrera lesquels sont déjà sortis pour { $version }.
    .go = Attendre { $version }…
wait-page-next = Attendre la prochaine version
    .about = Quand une nouvelle version de Minecraft sortira, « { main-nav-home } » montrera quels mods sont prêts pour elle.
    .go = Attendre la prochaine
wait-page-waiting = On attend { $n } { $n ->
        [one] mod
       *[other] mods
    }
wait-page-names = { $names }.
wait-who = Choisir les mods…
wait-stop = Ne plus attendre

wait-choose = Attendre Minecraft { $version }
    .about = Coche les mods sans lesquels tu ne changeras pas de version. Quand ils seront tous sortis pour { $version }, un bouton pour changer apparaîtra dans « { main-nav-home } ».
    .ok = Attendre
wait-choose-ready = { $n ->
        [one] { $n } mod sur { $all } est déjà prêt
       *[other] { $n } mods sur { $all } sont déjà prêts
    }
wait-choose-list = Pas encore prêts
wait-choose-risk = Sans lui, des choses disparaîtront dans { $place }
wait-choose-held = Déjà sorti, mais il a besoin { $kind ->
        [library] de la bibliothèque
       *[mod] du mod
    } { $needs }, pas encore { $kind ->
        [library] sortie
       *[mod] sorti
    }
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Déjà sorti, mais ne marche pas encore avec { $needs }
wait-choose-stale = Pas mis à jour depuis plus d'un an, il ne sortira peut-être jamais
wait-choose-updated = Mis à jour { $ago }
wait-choose-not-yet = Pas encore de version pour elle
wait-choose-libraries = Inutile de cocher les bibliothèques : un mod est prêt quand celles dont il a besoin sont sorties aussi.
wait-choose-unknown = { $n ->
        [1] { $names } ne vient pas de Modrinth, je ne peux rien savoir de lui. Regarde chez son auteur.
       *[other] { $names } ne viennent pas de Modrinth, je ne peux rien savoir d'eux. Regarde chez leurs auteurs.
    }
wait-choose-net = Tant que tu attends, Modivi demande une fois par jour à Modrinth et à { $loader } ce qui est sorti.

wait-home = On attend Minecraft { $version }
wait-home-next = On attend la prochaine version de Minecraft
    .text = La plus récente est { $version }, et tu l'as déjà. Quand la prochaine sortira, je montrerai quels mods sont prêts pour elle.
wait-home-ready = Tous les mods que tu attendais sont sortis pour Minecraft { $version }
wait-home-off = { $n ->
        [1] { $names } n'est pas encore sorti : il sera désactivé au changement.
       *[other] { $names } ne sont pas encore sortis : ils seront désactivés au changement.
    }
wait-home-asking = Je regarde ce qui est déjà sorti…
wait-home-silent = Je n'ai pas encore pu savoir ce qui est sorti. Je réessaierai plus tard.
wait-home-loader = { $loader } n'est pas encore sorti pour elle, et sans lui les mods ne marchent pas.
wait-home-newer = { $version } est déjà sortie, et des mods sortiront peut-être directement pour elle.
wait-home-held = Il ne manque que { $name } : il est sorti, mais { $kind ->
        [library] sa bibliothèque
       *[mod] le mod dont il a besoin,
    } { $needs }, pas encore.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Il ne manque que { $name } : il est sorti, mais ne marche pas encore avec { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Les nouvelles versions sont sorties, il reste à vérifier les fichiers.
wait-home-part = { $n ->
        [1] { $came } est déjà sorti.
       *[other] { $came } sont déjà sortis.
    } Il manque encore : { $rest }.
wait-home-names = Il manque encore : { $names }.
wait-home-old = { $site ->
        [none] C'était le cas { $ago } : depuis, il n'y a pas de connexion.
       *[other] C'était le cas { $ago } : depuis, { $site } ne répond pas.
    }
wait-newer = Attendre { $version }
wait-how = Comment changer
wait-absent = On attend encore { $n } { $n ->
        [one] mod
       *[other] mods
    } pour { $version }
    .about = { $names }. Quand ils sortiront, tu pourras les ajouter d'ici.
wait-put = Sortis pour { $version } : { $names }
    .ok = Installer
wait-missing = Ces mods n'existaient pas pour { $version } quand le jeu a été installé. Quand ils sortiront, le bouton « { wait-put.ok } » apparaîtra dans « { main-nav-home } ».
wait-missing-out = { $name } : déjà sorti
