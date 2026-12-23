net-link-report = Signaler un bug

net-link-wiki = Wiki

net-link-donate = Soutenir l'auteur

net-gb = { $gb } Go

net-gb-tenths = { $whole },{ $tenth } Go

net-installed = Installé : { $files }

net-dep-failed = {" "}(impossible d'installer un élément nécessaire – { $error })
net-from-fabric = { $name } (depuis le site de Fabric)

net-already = Déjà installé

net-installed-unchecked = Installé : { $name }. L'antivirus n'a pas répondu, donc ce fichier n'a pas pu être vérifié.

net-backed-up = Mis dans la sauvegarde : { $name }

net-updated = Mis à jour : { $name }, version { $version }

net-disabled = Désactivé : { $name }
net-enabled = Activé : { $name }

net-restored = Remis comme avant : { $n } { $n ->
        [one] fichier
       *[other] fichiers
    }

net-wrote = Réglages écrits : { $file }

net-loader-updated = { $loader } est passé à { $version }

net-launcher-switched = Le launcher est passé à Minecraft { $mc } ({ $loader } { $version })

net-memory-set = Le jeu peut maintenant prendre jusqu'à { $gb } Go de mémoire

net-failed = erreur

net-loader-no-profile = { $loader } n'a pas envoyé la description de la version

net-loader-by-hand = { $loader } s'installe uniquement avec son propre installateur, depuis le site de { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Impossible de mettre { $loader } dans cette version : son fichier n'est pas fait comme celui de l'installateur, et on ne sait pas ce qu'on peut y changer. Rien n'y a été changé. L'installateur du site de { $loader } peut ajouter une version ordinaire à côté.

net-no-launcher-profile = le launcher n'a pas de profil avec la version { $version }

net-no-version = Modrinth n'a pas de version pour { $loader } { $mc }

net-no-version-plain = Modrinth n'a pas de version pour le jeu { $mc } sans mods

net-no-version-any = Modrinth n'a pas de version pour le jeu { $mc }

net-no-files = cette version n'a aucun fichier

net-odd-path = chemin bizarre

net-suspicious-link = lien suspect : { $url }

net-odd-name = nom de fichier bizarre : { $file }

net-danger = l'antivirus a trouvé une menace dans « { $file } », donc ce mod n'a pas été installé

net-github-wait = GitHub demande d'attendre une minute : trop de recherches d'affilée

net-read-enough = assez lu

net-no-ranges = le serveur ne donne pas le fichier par morceaux

net-before-start = avant le début du fichier

net-no-size = taille inconnue

net-unreadable = lecture impossible

net-file-failed = { $name } : { $why }
net-why-offline = internet a été coupé. « Réessayer » reprendra là où ça s'est arrêté.
net-why-broke = la connexion a été coupée trois fois. « Réessayer » reprendra là où ça s'est arrêté.
net-why-broke-parts = la connexion a été coupée trois fois. « { queue-parts } » reprendra là où ça s'est arrêté.
net-why-down = { $site } ne répond pas en ce moment. Réessaie dans quelques minutes.
net-why-closed = { $site } bloque ce réseau.
net-why-gone = ce fichier n'est plus sur { $site }.
net-why-spoilt = le fichier est arrivé abîmé deux fois.
net-why-full = il n'y a pas assez de place sur le disque.
net-why-denied = pas le droit d'écrire dans le dossier du jeu.
net-why-locked = un autre programme utilise le fichier — sûrement le jeu ou le launcher.
net-why-stopped = arrêté.
net-say-net = pas de connexion à { $site }. Vérifie Internet.
net-say-down = { $site } ne répond pas en ce moment. Réessaie dans quelques minutes.
net-say-closed = { $site } bloque ce réseau.
net-say-busy = { $site } demande d'attendre une minute : trop de demandes d'affilée.
net-say-old = { $site } ne répond plus à cette version de Modivi. Mets Modivi à jour.
net-say-clock = impossible de vérifier que c'est bien { $site } : l'horloge de l'ordinateur semble fausse. Elle indique le { $day }/{ $month }/{ $year }. Vérifie la date et l'heure.
net-say-swapped = quelque chose entre Modivi et { $site } remplace la connexion : le plus souvent un antivirus, ou le réseau de l'école ou du travail. Essaie depuis un autre réseau.
net-say-gone = { $site } n'a pas ça : il a peut-être été retiré.
net-say-odd = { $site } a répondu quelque chose d'incompréhensible. Réessaie un peu plus tard.

net-install-made = Le launcher Minecraft a une nouvelle configuration « { $name } »
net-install-there = La configuration « { $name } » est déjà dans le launcher Minecraft
net-install-removed = Configuration « { $name } » retirée : son dossier est dans les sauvegardes de Modivi
net-install-gone = Il n'y a pas de configuration « { $name } » dans le launcher Minecraft
net-install-open = Ferme d'abord le jeu de la configuration « { $name } »
net-install-made-in = { $launcher } a une nouvelle configuration « { $name } »
net-install-folder = Le dossier « { $path } » est déjà pris : donne un autre nom à la configuration
net-install-unsafe = Modivi ne retirera pas le dossier « { $path } » en entier : ce n'est pas le dossier d'un seul jeu. Retire la configuration dans le launcher Minecraft lui-même et trie le dossier toi-même

net-settings-stale = Les paramètres de « { $file } » ont changé. Je les ai laissés tels quels. Rouvre les paramètres.

# Old queued settings write without the original fingerprint.
net-settings-legacy = Cette ancienne tâche ne contient pas la version initiale. Rouvre les paramètres et refais la modification.
