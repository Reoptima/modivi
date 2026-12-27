sharing-title = Partager un modpack
sharing-about = Donne ton modpack en fichier, en image ou par Wi-Fi, ou prends celui de quelqu'un d'autre.

sharing-give = Donner le mien

sharing-take = Prendre celui de quelqu'un

sharing-picture = Image du modpack

sharing-picture-hint = Le plus simple : je copie une image, et tu la colles dans le chat. Celui qui la reçoit n'a qu'à la copier et appuyer sur « { sharing-take-paste } » ou { $keys } dans Modivi. Dans l'image, il n'y a que ce qui est sur Modrinth.

sharing-picture-make = Faire l'image

sharing-wifi = Par Wi-Fi, vers un ordinateur à côté

sharing-wifi-hint = Si les deux ordinateurs sont sur le même Wi-Fi. Tout passe, même les mods qui ne viennent pas de Modrinth. Sur l'autre ordinateur, on ouvre « Prendre celui de quelqu'un » puis « Par Wi-Fi ».

sharing-wifi-start = Partager par Wi-Fi

sharing-file = Fichier du modpack

sharing-file-hint = Celui qui reçoit ce fichier n'a qu'à le choisir dans Modivi, dans « { sharing-take } », ou le glisser dans la fenêtre – et il aura les mêmes mods, packs de ressources et shaders. Le fichier s'ouvre aussi dans Prism et dans Modrinth App.

sharing-save = Tout enregistrer dans « Téléchargements »

sharing-pick = Choisir ce qu'on y met…
    .tip = Enlève ce que tu ne veux pas partager, ou prends seulement ce qu'il faut

sharing-list = Liste en texte

sharing-list-hint = Des noms et des liens – à envoyer dans un chat.

sharing-copy = Copier la liste

sharing-copied = Liste copiée – colle-la dans le chat

sharing-server = Mods pour le serveur

sharing-server-hint = Je mets dans un dossier à part seulement ce dont le serveur a besoin (sans minicartes, shaders et autres choses « pour les yeux ») et j'écris quel Fabric y installer.

sharing-server-make = Préparer les mods pour le serveur
sharing-server-own = Le serveur est sur cet ordinateur ? Ouvre « { own_server-title } »
    .tip = Là, Modivi compare lui-même les mods du serveur avec les tiens et les arrange

sharing-server-done = Mods pour le serveur prêts : { $folder }

sharing-server-failed = Ça n'a pas marché : les mods pour le serveur n'ont pas pu être préparés – { $error }

sharing-take-wifi = Par Wi-Fi

sharing-take-wifi-hint = Si l'ordinateur avec le modpack est à côté, sur le même Wi-Fi, et qu'on y a déjà cliqué sur « Partager par Wi-Fi ».

sharing-take-wifi-find = Chercher des modpacks à côté

sharing-take-picture = Par une image

sharing-take-picture-hint = Copie l'image du modpack dans le chat et clique sur « { sharing-take-paste } » (ou { $keys }). Une image enregistrée dans un fichier : choisis-la avec le bouton ou glisse-la dans cette fenêtre.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Coller l'image
    .tip = Je prends l'image que tu as copiée, comme avec { $keys }, et je te montre ce qu'il y a dans ce modpack.
sharing-take-picture-choose = Choisir une image…

sharing-take-file = Par un fichier

sharing-take-file-hint = Choisis le fichier du modpack (.mrpack) avec le bouton ou glisse-le dans cette fenêtre. Je te montre d'abord ce qui va changer, et ce n'est qu'après que je te demande.
sharing-take-file-choose = Choisir le fichier du modpack…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Une fenêtre pour choisir un fichier s'ouvre, directement dans « Téléchargements ». Tu peux aussi choisir dans n'importe quel autre dossier.

sharing-pack-saving = J'enregistre le modpack…

sharing-pack-saved = Modpack enregistré : { $file }

sharing-pack-failed = Ça n'a pas marché : le modpack n'a pas pu être enregistré – { $error }

sharing-picture-name = Modpack pour Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }

sharing-picture-packs = { $n ->
        [one] { $n } pack de ressources
       *[other] { $n } packs de ressources
    }

sharing-picture-shaders = { $n ->
        [one] { $n } shader
       *[other] { $n } shaders
    }

sharing-picture-how = Copie cette image et clique sur « { sharing-take-paste } » ou { $keys } dans Modivi – et tu auras le même modpack.

sharing-picture-left = { $n ->
        [1] N'a pas pu aller dans l'image, car il n'est pas sur Modrinth : { $names }. Un fichier comme ça ne passe que dans un fichier de modpack.
       *[other] N'ont pas pu aller dans l'image, car ils ne sont pas sur Modrinth ({ $n }) : { $names }. Ces fichiers ne passent que dans un fichier de modpack.
    }

sharing-picture-copy = Copier l'image

sharing-picture-save = Enregistrer dans « Téléchargements »

sharing-picture-copied = Image copiée – colle-la dans le chat ({ $keys })

sharing-picture-saved = Image enregistrée : { $file }

sharing-picture-save-failed = Ça n'a pas marché : l'image n'a pas pu être enregistrée – { $error }

sharing-picture-too-big = Ça n'a pas marché : autant de fichiers ne tiennent pas dans une seule image. Enregistre plutôt un fichier de modpack.

sharing-picture-empty = Ça n'a pas marché : aucun des fichiers choisis n'est sur Modrinth.

sharing-give-title = Je partage par Wi-Fi

sharing-give-code = Code du modpack

sharing-give-how = Sur l'autre ordinateur, ouvre Modivi, puis « { main-nav-more } », « { sharing-title } », l'onglet « { sharing-take } » et « { sharing-take-wifi } ». Ce modpack y sera avec le code { $code }.

sharing-give-waiting = J'attends que quelqu'un prenne le modpack…

sharing-give-served = Fichiers donnés : { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows peut demander si Modivi a le droit d'utiliser le réseau. Clique sur « { $allow } », sinon les autres ordinateurs ne te verront pas.
    [macos] macOS peut demander si Modivi a le droit d'accepter les connexions entrantes. Autorise-le, sinon les autres ordinateurs ne te verront pas.
   *[other] Si un pare-feu est activé sur l'ordinateur, autorise-y les connexions entrantes pour Modivi, sinon les autres ordinateurs ne te verront pas.
}
sharing-allow-access = Autoriser l'accès
sharing-cancel = Annuler

sharing-give-trouble = Les autres ordinateurs ne te voient pas ?

sharing-give-trouble-text = { $os ->
    [windows] Vérifie que vous êtes sur le même Wi-Fi et que ce n'est pas un réseau invité. Si Windows a posé la question du réseau et qu'on a cliqué sur « { $cancel } », autorise Modivi dans les paramètres de Windows : trouve Modivi dans la liste et coche les deux cases. Il faut pour cela les droits d'administrateur sur cet ordinateur.
    [macos] Vérifie que vous êtes sur le même Wi-Fi et que ce n'est pas un réseau invité. Si macOS a posé la question du réseau et que les connexions ont été refusées, autorise-les pour Modivi dans les réglages du pare-feu de macOS. Il faut pour cela les droits d'administrateur sur cet ordinateur.
   *[other] Vérifie que vous êtes sur le même Wi-Fi et que ce n'est pas un réseau invité. Si un pare-feu est activé sur l'ordinateur (ufw ou firewalld, par exemple), autorise-y les connexions entrantes pour Modivi.
}

sharing-give-settings = Ouvrir les paramètres de Windows

sharing-give-stopped = Le partage par Wi-Fi est terminé : personne n'a pris le modpack pendant 15 minutes.

sharing-give-failed = Ça n'a pas marché : le partage par Wi-Fi n'a pas pu démarrer – { $error }

sharing-give-resume-title = Tu partageais un modpack par Wi-Fi

sharing-give-resume = Modivi s'est fermé pendant que tu partageais un modpack. Le partager à nouveau pour qu'on puisse le prendre en entier ?

sharing-give-resume-ok = Partager à nouveau

sharing-give-resume-no = Pas besoin

sharing-take-title = Modpacks à côté

sharing-take-looking = Je cherche des modpacks sur ton Wi-Fi…

sharing-take-none = Personne pour l'instant. Vérifie :

sharing-take-none-shared = on a cliqué sur « Partager par Wi-Fi » sur l'autre ordinateur, et un code s'y affiche ;

sharing-take-none-network = vous êtes sur le même Wi-Fi, et ce n'est pas un réseau invité ;

sharing-take-none-allowed = si là-bas on a demandé si Modivi peut utiliser le réseau, il fallait l'autoriser.

sharing-take-found = Compare le code avec l'écran de l'autre ordinateur et clique sur « Prendre ».

sharing-take-other-game = Ce modpack est pour Minecraft { $theirs }, et toi, tu as { $mine }.

sharing-take-get = Prendre

sharing-take-failed = Ça n'a pas marché : impossible de prendre le modpack – { $why }

sharing-take-unreachable = l'autre ordinateur ne répond pas. La fenêtre de partage y est peut-être déjà fermée ? Réessaie.

sharing-take-cut = la connexion a été coupée. Réessaie.

sharing-take-too-big = le modpack est trop gros.

sharing-take-listing = Je reçois la liste…

sharing-take-unfinished = Pas terminé : un modpack par Wi-Fi, fichiers reçus : { $done } sur { $total }.

sharing-take-wrong = le fichier « { $file } » n'est pas arrivé comme le dit la liste.

sharing-get-from-friend = Les fichiers viendront directement de l'autre ordinateur – pas besoin d'internet pour ça.

sharing-get-title = Je prends un modpack par Wi-Fi

sharing-get-step-list = Liste

sharing-get-step-files = Fichiers

sharing-get-step-put = Installation

sharing-get-step-check = Vérification
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step } : fait
sharing-get-step-now = { $step } : en cours

sharing-get-files = Fichiers reçus : { $done } sur { $total } ({ $size } sur { $all })

sharing-get-now = En ce moment : { $file }

sharing-get-waiting = On ne voit pas l'autre ordinateur pour l'instant. J'attends que le partage par Wi-Fi y soit de nouveau ouvert – tout ce qui est reçu est gardé.

sharing-get-later = Tu peux fermer la fenêtre, et même Modivi : la prochaine fois, je reprendrai au même endroit.

sharing-get-paused = Pas terminé : fichiers reçus : { $done } sur { $total }. Continuer ? Sur l'autre ordinateur, il faut rouvrir le partage par Wi-Fi.

sharing-get-putting = Je mets les fichiers à leur place…

sharing-get-done = C'est fait ! Tous les fichiers sont à leur place : { $n }.

sharing-get-missing = Fichiers pas à leur place : { $n } – { $names }. Tu peux réessayer.

sharing-get-continue = Continuer

sharing-get-cancel = Tout annuler

sharing-pick-title = Ce qu'on met dans le modpack

sharing-pick-hint = Décoche ce que tu ne veux pas partager – ou clique sur « { windows-untick-all } » et coche seulement ce qu'il faut. Ce dont les mods cochés ont besoin pour se lancer, je le mets moi-même.

sharing-pick-find = Chercher…

sharing-pick-mods = Mods ({ $n })

sharing-pick-libraries = Bibliothèques ({ $n })

sharing-pick-packs = Packs de ressources ({ $n })

sharing-pick-shaders = Shaders ({ $n })

sharing-pick-needed = nécessaire pour « { $name } »

sharing-pick-strange = ne vient pas de Modrinth : arrivera non coché

sharing-pick-strange-picture = ne vient pas de Modrinth : ne peut pas aller dans une image

sharing-strangers = Pas de Modrinth : { $names }. { $n ->
    [one] Ce mod arrivera non coché, et celui qui le prend décidera s'il l'installe.
   *[other] Ces mods arriveront non cochés, et celui qui les prend décidera s'il les installe.
}

sharing-pick-save = Enregistrer dans « Téléchargements » ({ $n })

sharing-pick-picture = Faire l'image ({ $n })

sharing-pick-wifi = Partager par Wi-Fi ({ $n })


sharing-import-failed = Ça n'a pas marché : le modpack ne s'est pas ouvert – { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = ce fichier n'est pas une image, ou il ne s'ouvre pas

sharing-import = Installer le modpack « { $name } » ?
    .ok = Installer
    .nothing = Rien à installer : tu as déjà tout ce qui est dans ce modpack.
    .pick = Coche ce que tu veux prendre. Tes mods qui ne sont pas dans le modpack restent où ils sont.

sharing-world-card-hint = Un seul fichier : ton monde et les mods avec lesquels on y a joué.

sharing-world-card-button = Choisir un monde

sharing-world-take = Un monde avec ses mods

sharing-world-take-hint = Choisis le fichier du monde (.mrpack ou .zip) avec le bouton ou glisse-le dans cette fenêtre. Le monde apparaîtra dans « Solo » à côté des tiens, et tes mondes restent comme ils sont.
sharing-world-take-choose = Choisir le fichier du monde…

sharing-world-import = Installer le monde « { $world } » avec ses mods ?
    .alone = Installer le monde « { $world } » ?

sharing-way-why-game = Le modpack est fait pour « { $theirs } » et tu as « { $mine } » : donc une configuration à part. Ton jeu et ses mondes ne changent pas.
sharing-way-why-mods = « { $game } » a déjà ses propres mods, et le modpack a été fait sans eux : donc une configuration à part.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Où créer le dossier de la nouvelle configuration

sharing-get-blocked = Fichiers bloqués par l'antivirus : { $n }. Je ne les téléchargerai plus.

sharing-changed-pack = Si le modpack a changé, annule le transfert et sélectionne-le à nouveau.
