crash-what-block = bloc

crash-what-mob = créature

crash-what-item = objet

crash-what-picture = image

crash-when = { $day } { $month ->
        [1] janvier
        [2] février
        [3] mars
        [4] avril
        [5] mai
        [6] juin
        [7] juillet
        [8] août
        [9] septembre
        [10] octobre
        [11] novembre
       *[12] décembre
    }, { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } – { $to }

crash-pc-memory = L'ordinateur n'avait plus assez de [mémoire vive](term-ram), et [Java](term-java) a dû s'arrêter. Avant de jouer, ferme le navigateur et les autres programmes lourds.

crash-pc-memory-too-much = L'ordinateur n'avait plus assez de [mémoire vive](term-ram), et [Java](term-java) a dû s'arrêter. Avant de jouer, ferme le navigateur et les autres programmes lourds. En plus, on a donné trop de mémoire au jeu : { $now } Go sur les { $pc } Go de l'ordinateur. Il vaut mieux lui laisser { $give } Go.

crash-memory-give = Le jeu n'avait plus assez de [mémoire](term-game-memory) : il pouvait en prendre jusqu'à { $now } Go. Donne-lui { $give } Go – ton ordinateur a { $pc } Go, il en restera assez pour les autres programmes.

crash-memory-max = Le jeu n'avait plus assez de [mémoire](term-game-memory), et tu ne peux pas lui donner plus de { $now } Go : ton ordinateur n'a que { $pc } Go. Une distance d'affichage plus petite dans les options du jeu ou moins de mods peuvent aider.

crash-memory-launcher = Le jeu n'avait plus assez de [mémoire](term-game-memory). Donne-lui-en plus : dans le launcher Minecraft, ouvre « Installations », choisis ta version, clique sur « Plus d'options » et, dans « [Arguments JVM](term-jvm-args) », augmente le nombre après -Xmx (-Xmx6G, c'est 6 Go).

crash-memory-launcher-had = Le jeu n'avait plus assez de [mémoire](term-game-memory) (il avait jusqu'à { $mb } Mo). Donne-lui-en plus : dans le launcher Minecraft, ouvre « Installations », choisis ta version, clique sur « Plus d'options » et, dans « [Arguments JVM](term-jvm-args) », augmente le nombre après -Xmx (-Xmx6G, c'est 6 Go).

crash-memory-other = Le jeu n'avait plus assez de [mémoire](term-game-memory). Donne-lui-en plus : ouvre les réglages de cette instance dans { $launcher } et augmente-y la mémoire.

crash-memory-other-had = Le jeu n'avait plus assez de [mémoire](term-game-memory) (il avait jusqu'à { $mb } Mo). Donne-lui-en plus : ouvre les réglages de cette instance dans { $launcher } et augmente-y la mémoire.

crash-java-mod = « { $name } » est fait pour une version de Minecraft plus récente : il lui faut [Java](term-java) { $need }, mais le jeu tourne avec Java { $have }. Installe sa version pour ton jeu.

crash-java-some = Un mod est fait pour une version de Minecraft plus récente : il lui faut [Java](term-java) { $need }, mais le jeu tourne avec Java { $have }. Installe des mods pour ta version du jeu.

crash-java-newer = Un mod est fait pour une version de Minecraft plus récente que la tienne. Installe des mods pour ta version du jeu.

crash-missing-in-game = { $who ->
        [named] « { $name } »
       *[some] Un mod
    } cherche dans le jeu lui-même quelque chose qui n'y est pas : il est fait pour une autre version de Minecraft. Installe sa version pour ton jeu.

crash-missing-in-mod = { $who ->
        [named] « { $name } »
       *[some] Un mod
    } cherche dans « { $owner } » quelque chose qui n'y est pas : leurs versions ne vont pas ensemble. Mets les deux à jour – ou reviens à l'ancienne version de « { $owner } » si tu l'as mis à jour récemment.

crash-missing-mod = { $who ->
        [named] « { $name } »
       *[some] Un mod
    } cherche une partie d'un autre mod ({ $part }), mais elle n'est pas là. Il faut sûrement un mod de plus : la page du mod dit ce dont il a besoin.

crash-mixin = « { $name } » n'a pas réussi à intégrer son code dans le jeu. Cela arrive quand le mod est fait pour une autre version de Minecraft ou gêne un autre mod. Mets-le à jour – ou désactive-le.

crash-loading = Le mod « { $name } » ne s'est pas chargé et le jeu s'est arrêté. Cela arrive quand il est fait pour une autre version de Minecraft ou qu'il contient une erreur. Mets-le à jour – ou désactive-le.

crash-disk-full = Il n'y a plus de place sur le disque, et le jeu n'a pas pu écrire un fichier. Libère de la place : dans « { space-title } », tu vois ce qui en prend le plus.

crash-gpu = Le jeu tournait sur la carte graphique la plus faible, « { $used } », alors que l'ordinateur en a une plus forte : « { $better } ». { $os ->
    [windows] Active-la pour Minecraft : dans les paramètres graphiques de Windows, clique sur « { $browse } », { $java ->
            [found] choisis le Java du jeu (tu peux copier son chemin avec le bouton)
           *[unknown] choisis le javaw.exe qui lance le jeu
        } et mets « { $high } ».
    [macos] Pour que le jeu utilise la plus forte, désactive le changement automatique de carte graphique dans les réglages de batterie de macOS.
   *[other] Lance le jeu sur la plus forte : beaucoup de launchers ont un réglage pour ça, sinon la variable d'environnement DRI_PRIME=1 aide (avec une carte NVIDIA, la commande prime-run).
}
crash-browse = Parcourir
crash-high-performance = Hautes performances

crash-driver = C'est le pilote de la carte graphique qui a planté, pas le jeu lui-même. Le plus souvent, il suffit d'installer un pilote récent depuis le site du fabricant de la carte graphique.

crash-driver-vendor = C'est le pilote de la carte graphique qui a planté, pas le jeu lui-même. Le plus souvent, il suffit d'installer un pilote récent depuis le site de { $vendor }.

crash-maximum = { $rule } ou antérieure
crash-fabric-missing = Il manquait alors { $target } pour { $owner }.
crash-fabric-conflict = { $owner } est incompatible avec { $target }. La version installée était { $found }.
crash-fabric-version = { $owner } nécessitait { $target }. La version installée était { $found }.
crash-fabric-unknown = { $name } – aucune version active confirmée
crash-fabric-now = Dans le jeu maintenant · { $list }
crash-startup = Le chargeur de mods a refusé de lancer le jeu : il manque des mods ou ils ne vont pas ensemble. Va voir sur la page « Mon jeu » – il y a sûrement déjà un bouton qui répare ça.

crash-shaders-not-it = Les shaders ne sont pas en cause : le jeu a planté avec et sans eux.

crash-shaders-on = Pendant le plantage, ces shaders étaient activés : { $names }.

crash-shaders-try = Pendant le plantage, ces shaders étaient activés : { $names }. Essaie un autre shader ou joue sans shaders – si le plantage disparaît, c'est à cause d'eux.

crash-suspect-gone = « { $name } » a été retiré depuis. Si le plantage ne revient pas, c'était lui.

crash-suspect-updated = « { $name } » a été mis à jour depuis (c'était { $then }, c'est { $now }) – l'erreur est peut-être déjà corrigée.

crash-suspect-off = Désactive « { $name } » et refais les mêmes actions dans le jeu. Réactive ensuite le mod et compare le résultat.

crash-suspect-several = Le rapport ne montre pas lequel de ces mods est en cause. Vérifie-les un par un, en commençant par « { $name } » : désactive-le, refais les mêmes actions dans le jeu, puis réactive-le. Si le plantage disparaît sans l'un des mods, c'est très probablement lui.

crash-no-suspect = Le rapport ne montre pas quel mod est en cause. Si le plantage revient, ouvre le rapport et montre-le à celui qui a rassemblé les mods ou à l'auteur du mod.

crash-only-engine = L'erreur ne montre que des mods par lesquels passe presque tout – ils sont rarement en cause. Si le plantage revient, montre le rapport à l'auteur de l'un d'eux.

crash-pack = Tu peux aussi désactiver un moment le pack de ressources « { $name } » : il change ce sur quoi le jeu a planté.
