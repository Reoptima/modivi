# Texts of src/own_server/: «Mon serveur», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client, its mods the modpack client; a mod is
# côté client, côté serveur or needed on both (Modrinth's «Côté client», «Côté serveur», «Client et serveur»).
# [words](term-…) marks words a tip explains: keep the mark round the same words of your language, with the
# same id. A line of a text may not start with "[".

# The page's name: «Ещё», Ctrl+K and the share button take it from here.
own_server-title = Mon serveur
own_server-about = Un serveur dans un dossier de cet ordinateur : Modivi compare ses mods avec le modpack client et aide à les synchroniser.
own_server-empty = Montre à Modivi le dossier de ton serveur
    .text = Cherche [server.properties](term-properties), le dossier mods et le fichier de démarrage. Modivi enregistre les résultats dans le dossier modivi sans démarrer le serveur.
own_server-add-first = Choisir le dossier du serveur
own_server-add = Ajouter un serveur
    .tip = Choisir un autre dossier de serveur
own_server-forget = Retirer de la liste
    .tip = Le serveur disparaît seulement de cette liste. Son dossier et ses fichiers restent comme ils étaient.
# The title of the system's window for picking a folder.
own_server-pick = Où est ton serveur ?
own_server-reading = Je lis le dossier du serveur…
own_server-checking = Je vérifie les mods du serveur…
# $folder: the folder's path.
own_server-gone = Il n'y a plus de serveur dans le dossier { $folder } : il a été déplacé ou supprimé.

## What a picked folder is
own_server-is-game = C'est le dossier d'un jeu, pas d'un serveur
    .text = { $folder } contient les fichiers du client. Pour un serveur, choisis le dossier où se trouve [server.properties](term-properties).
own_server-as-game = Ouvrir comme jeu
own_server-not-server = Il n'y a pas de serveur ici
    .text = { $folder } ne contient ni [server.properties](term-properties) ni les fichiers que crée un serveur. Choisis le dossier d'où le serveur est lancé.
own_server-both = Ici, il y a un jeu et un serveur
    .text = { $folder } contient les fichiers d'un client et d'un serveur. Ouvrir ce dossier comme serveur ?
    .ok = Ouvrir comme serveur

## The server's card
own_server-on = Démarré
own_server-off = Arrêté
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } sans mods
own_server-runs-unknown = { $engine } · impossible de savoir la version du jeu
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = Le serveur n'a pas de [chargeur de mods](term-loader) : les mods restent dans leur dossier et ne marcheront pas.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Le serveur répond à [{ $address }](term-address) : { $online } joueurs sur { $max }
    .note = Tant que le serveur est démarré, Modivi ne change pas ses fichiers. Regarder et comparer reste possible.
own_server-held = Le serveur est démarré : ses fichiers sont utilisés
own_server-silent = Personne ne répond à [{ $address }](term-address) : le serveur est arrêté
own_server-eula-none = Le serveur n'a jamais été lancé. Au premier lancement, il crée le fichier eula.txt et s'arrête aussitôt : c'est sa façon de demander d'accepter l'[EULA](term-eula).
own_server-eula-false = Le serveur ne se lancera pas tant que eula.txt ne dit pas eula=true : c'est ainsi qu'on accepte l'[EULA](term-eula). Lis l'accord et, si tu es d'accord, change-le toi-même : Modivi n'accepte pas à ta place.
own_server-eula-read = Lire l'EULA
own_server-eula-open = Ouvrir eula.txt
    .tip = Le fichier s'ouvre dans un programme de texte : change-y false en true et enregistre
own_server-again = { common-check-again }
    .tip = Relire le dossier du serveur et demander s'il est démarré
own_server-world = Ouvrir le monde
    .tip = La carte du monde de ce serveur, ses joueurs et leurs progrès. Ici, tu peux seulement regarder : Modivi ne change rien dans le monde.
own_server-folder = Ouvrir le dossier
own_server-history = { history-title }
    .tip = Ce que Modivi a changé sur ce serveur. Chaque changement peut être annulé.
# $n: how many problems.
own_server-problems = Ce qui gêne le serveur ({ $n })

## The server against the player's game, the client
own_server-verdict-in = Le [modpack client](term-client-pack) correspond au serveur : les joueurs pourront entrer avec
# $n: how many mods.
own_server-verdict-maybe = Les mods sont les mêmes, mais { $n } { $n ->
        [one] mod est
       *[other] mods sont
    } dans d'autres versions : le serveur risque de ne pas laisser entrer les joueurs
own_server-verdict-out = Avec ce [modpack client](term-client-pack), on ne peut pas entrer sur le serveur
own_server-verdict-game = Le serveur a une autre version du jeu ou un autre [chargeur de mods](term-loader)
own_server-count-not-on-server = Sur le serveur, il manque { $n } { $n ->
        [one] mod
       *[other] mods
    } du modpack client
own_server-count-not-mine = Dans le modpack client, il manque { $n } { $n ->
        [one] mod
       *[other] mods
    } du serveur
own_server-count-other = { $n } { $n ->
        [one] mod est
       *[other] mods sont
    } dans d'autres versions
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = Le modpack client, ce sont les mods de ton jeu { $game }
own_server-asking-modrinth = Je demande encore à Modrinth quels mods sont [côté client](term-client-mod) et lesquels sont [côté serveur](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = Le serveur a { $server } et le client { $mine }. Il faut d'abord la même version du jeu et le même [chargeur de mods](term-loader) : les mods d'une autre version n'y marcheront pas.
# $engine: the server's loader.
own_server-loader-where = Modivi ne change pas le chargeur du serveur. Il s'installe avec l'installateur pour serveur du site de { $engine }.
own_server-loader-none = Le serveur n'a pas de [chargeur de mods](term-loader). Il s'installe avec un installateur pour serveur, par exemple celui du site de Fabric. Modivi n'y touche pas.
own_server-to-server = Synchroniser avec le client
    .tip = Mettre sur le serveur les mods du modpack client dont il a besoin, remplacer les autres versions par les tiennes et retirer les mods côté client. Je te montre d'abord une liste avec des cases à cocher.
    .ok = Synchroniser
    .note = Je change des choses dans le dossier du serveur « { $name } ». Tout ce qui est remplacé ou retiré va dans une copie : tu peux l'annuler dans « { history-title } » de ce serveur.
own_server-to-game = Récupérer du serveur
    .tip = Mettre dans le client les mods du serveur qu'il n'a pas, et leurs versions plus récentes. Je te montre d'abord une liste avec des cases à cocher.
    .ok = Récupérer
    .note = Je récupère les mods du dossier du serveur « { $name } » et je les mets dans ton jeu. Tu peux l'annuler dans « { history-title } ».
own_server-share = Partager le modpack client
    .tip = Donne aux joueurs le modpack client en fichier, en image ou par Wi-Fi. S'il correspond au serveur, ils pourront entrer avec.
own_server-nothing = Rien à changer : tout correspond déjà
# A batch for a server that is running. $name: the server's folder.
own_server-running = Le serveur « { $name } » est démarré
    .ok = { own_server-again }
    .note = Tant que le serveur est démarré, les mods ne sont pas changés : il les utilise, et les nouveaux ne marcheraient qu'après un redémarrage. Arrête le serveur, puis clique sur « { own_server-again } ».

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Client et serveur ({ $n })
    .text = Ces mods sont nécessaires dans le [client](term-client) et sur le serveur, dans les mêmes versions : sinon le serveur ne laisse pas entrer le joueur.
own_server-group-server = Mods côté serveur ({ $n })
    .text = Les [mods côté serveur](term-server-mod) ne fonctionnent que sur le serveur : ils sont absents du client, c'est normal.
own_server-group-game = Mods côté client ({ $n })
    .text = Les [mods côté client](term-client-mod) ne fonctionnent que dans le jeu : le serveur n'en a pas besoin.
own_server-group-unknown = Côté non indiqué ({ $n })
    .text = Modrinth ne connaît pas ces mods, et les mods n'indiquent pas leur [côté](term-side). Décide toi-même.
own_server-group-notes = Pour info ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name } : dans le client { $mine }, sur le serveur { $theirs }
own_server-row-not-on-server = { $name } – pas sur le serveur
own_server-row-not-mine = { $name } – pas dans le client
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Pareils ({ $n }) : { $names }
own_server-row-extra = { $name } – [mod côté client](term-client-mod) sur le serveur : peut l'empêcher de démarrer
own_server-row-skipped = { $name } – [mod côté client](term-client-mod) sur le serveur : le serveur ne le charge pas, tu peux l'enlever
own_server-row-unsure-mine = { $name } – dans le client, pas sur le serveur
own_server-row-unsure-theirs = { $name } – sur le serveur, pas dans le client

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Mettre sur le serveur
own_server-group-swap = Autre version sur le serveur – mettre celle du client
own_server-group-extra = Mods côté client – retirer du serveur
own_server-group-out = Seulement sur le serveur, mais le client en a aussi besoin – retirer du serveur
own_server-group-unsure = Côté non indiqué – mettre sur le serveur
own_server-group-take = Mettre dans le client
own_server-group-newer = Plus récents sur le serveur
own_server-group-unsure-game = Côté non indiqué – mettre dans le client
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name } : de { $from } à { $to }{ $newer ->
        [theirs] {" "}(plus récente sur le serveur)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name } : de { $from } à { $to }
own_server-line-out = { $name }
# Under the window's list of what stays as it is.
own_server-kept = { $name } – mod côté serveur, il reste

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Plugins ({ $n })
own_server-plugins-none = Le dossier plugins est encore vide.
own_server-plugins-update-all = Tout mettre à jour ({ $n })
    .tip = Les nouvelles versions de Modrinth pour ce serveur. Je te montrerai d'abord ce qu'elles apportent.
# The tip of a plugin's switch.
own_server-plugin-is-on = Le plugin est activé. Un plugin désactivé reste dans le dossier, le serveur ne le charge simplement pas.
own_server-plugin-is-off = Le plugin est désactivé. Active-le et le serveur le chargera au prochain démarrage.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = seulement pour Paper
own_server-plugin-not-on-modrinth = pas sur Modrinth
own_server-plugin-settings = Réglages
# $version: the new version.
own_server-plugin-update = Mettre à jour vers { $version }
own_server-settings = Réglages du serveur
    .tip = Les propriétés du serveur (server.properties) et ses autres fichiers de réglages, dans la même fenêtre que les réglages des mods
    .mods = Les propriétés du serveur (server.properties) et les réglages de ses mods du dossier config, dans la même fenêtre que les réglages des mods du jeu
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = ce n'est pas un plugin
own_server-plugin-is-mod = c'est un mod, pas un plugin : Paper et Spigot ne lancent pas de mods
own_server-plugin-broken = son plugin.yml ne peut pas être lu
# $file: the file; $why: one of the three above.
own_server-plugin-bad = Le dossier plugins contient « { $file } » : { $why }. Il n'a sans doute rien à faire là.
own_server-plugin-twice = Le plugin « { $name } » est présent en double. Le serveur n'en chargera qu'un – mieux vaut retirer l'ancien.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = Le plugin « { $name } » a besoin du plugin « { $dep } », qui est absent. Sans lui, « { $name } » ne démarrera pas.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = « { $name } » est fait pour Minecraft { $api } et plus récent, alors que le serveur est en { $mc }. Le serveur ne le chargera pas.
own_server-plugin-paper-only = « { $name } » ne fonctionne que sur Paper, et ce serveur est Spigot.
