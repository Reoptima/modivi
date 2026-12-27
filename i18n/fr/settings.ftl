# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Réglages de « { $name } »
settings-mod-about = Les mêmes réglages que dans le mod lui-même. Tout ce qui est enregistré peut être annulé dans « { history-title } ».
settings-server-about = Fichiers de réglages du serveur. Tout ce qui est enregistré peut être annulé dans « { history-title } » de ce serveur.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Les fichiers de réglages du serveur et de ses mods. Les fichiers cassés sont en haut : à cause d'eux, le serveur peut ne pas démarrer. Tout ce qui est enregistré peut être annulé dans « { history-title } » de ce serveur.
settings-shader-title = Shader « { $name } »
settings-shader-about = Les mêmes réglages que dans Iris. Ils s'appliquent quand le jeu démarre avec ce shader.
settings-all-title = Réglages des mods
settings-all-about = Les fichiers de réglages de tous les mods, et les shaders. Ceux qui sont cassés sont en haut : à cause d'eux, le jeu risque de ne pas démarrer.
settings-search = Chercher un réglage
settings-loading = Lecture des réglages…
settings-save = Enregistrer
    .tip = Montre d'abord ce qui va changer. L'ancien fichier va dans la sauvegarde et peut être remis.
settings-undo = Annuler les changements
    .tip = Tout remettre comme c'est maintenant dans le fichier
settings-undo-ask = Annuler les changements ?
    .text = Tout redeviendra comme c'est écrit dans le fichier en ce moment.
    .stay = Les garder
settings-changed = { $n ->
        [one] { $n } réglage changé, pas encore enregistré
       *[other] { $n } réglages changés, pas encore enregistrés
    }
settings-changed-some = Des changements ne sont pas encore enregistrés
settings-defaults = Réinitialiser
    .tip = Remettre tous les réglages du shader comme son auteur les a prévus

settings-leave = Enregistrer les changements ?
    .text = Des réglages ont été changés, mais pas encore enregistrés.
settings-leave-drop = Ne pas enregistrer
settings-leave-stay = Rester

settings-check = Vérifie ce qui va changer
    .text = Tout est bon ? Si quelque chose a bougé par erreur, clique sur « Remettre » à côté.
settings-check-warn = Si une valeur ne convient pas, un mod ou un shader peut casser et le jeu peut ne pas démarrer. Tu pourras alors revenir en arrière dans « { history-title } ».
settings-check-wait = Attends quelques secondes et regarde la liste : peut-être que quelque chose a changé par erreur
settings-check-back = Retour aux réglages
    .tip = Ne rien enregistrer pour l'instant
settings-check-keep = Remettre
    .tip = Laisser comme avant : { $value }
settings-check-new = Nouveau réglage : { $value }
settings-check-gone = Retiré du fichier, avant : { $value }
settings-check-text-only = Texte modifié dans « { $file } ».

settings-none = Ce mod n'a pas de fichiers de réglages que Modivi sait modifier.
settings-nothing-found = Rien trouvé.
settings-key-tip = Dans le fichier : { $key }
settings-tip-range = Possible de { $from } à { $to }
settings-tip-default = Par défaut : { $value }
settings-default = Par défaut
    .tip = Remettre ce que le mod prévoit : { $value }
settings-on = activé
settings-off = désactivé
settings-more = Afficher { $n } de plus
settings-as-text = En texte
    .tip = Montrer tout le fichier tel qu'il est écrit, et le corriger à la main
settings-as-list = En liste
settings-file-gone = Ce fichier n'existe pas encore : le mod l'écrira de nouveau au démarrage du jeu.
settings-locked = Modivi ne modifie pas ce fichier : ses lettres sont enregistrées à l'ancienne et seraient abîmées à l'enregistrement.
settings-only-lists = Il n'y a que des listes ici. On peut les corriger en ouvrant le fichier en texte.
settings-not-sure = Modivi ne comprend pas entièrement ce fichier : on ne peut le modifier qu'en texte, et Modivi n'y cherchera pas d'erreurs.
settings-text-ok = Aucune erreur
settings-text-bad = Erreur à la ligne { $line } : { $why }.

settings-broken-title = Ce fichier est cassé
settings-broken-text = Erreur à la ligne { $line } : { $why }. Tant que le fichier reste ainsi, le jeu risque de ne pas démarrer.
settings-back-good = Remettre comme avant
    .tip = Remettre la dernière bonne copie de ce fichier – Modivi les garde lui-même
settings-reset = Réinitialiser
    .tip = Mettre le fichier dans la sauvegarde : le mod l'écrira de nouveau, comme prévu, au démarrage du jeu.
settings-mend = Corriger à la main

settings-why-empty = le fichier est vide
settings-why-cut = le fichier s'arrête trop tôt, il manque un crochet fermant
settings-why-quote = des guillemets ne sont pas fermés
settings-why-comment = un commentaire n'est pas fermé
settings-why-colon = il manque les deux-points après le nom d'un réglage
settings-why-comma = il manque une virgule entre deux réglages
settings-why-extra = il y a quelque chose en trop après la fin du fichier
settings-why-odd = quelque chose d'incompréhensible est écrit ici

settings-shader-none = Ce shader n'a pas de réglages à lui.
settings-shader-main = Principal
settings-shader-profile = Profil
    .tip = Des ensembles de réglages tout prêts de l'auteur du shader : du plus rapide au plus beau
settings-shader-own = Personnalisé

# In place of the lists when there is nothing in them.
settings-all-empty = Pas encore de réglages. Les mods créent leurs fichiers de réglages quand le jeu tourne avec eux.
settings-all-broken = Cassés
settings-all-mods = Mods
settings-all-shaders = Shaders
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Fichiers du serveur
settings-all-other = Autres fichiers
    .text = Ces fichiers n'ont pas pu être reliés à un mod par leur nom.
settings-all-files = { $n ->
        [one] { $n } fichier de réglages
       *[other] { $n } fichiers de réglages
    }
settings-all-broken-pill = cassé

settings-rejected = Cette valeur ne convient pas. J'ai gardé la précédente.

## File navigation, sources and external changes
settings-unread = Impossible de lire le fichier. { $why }
settings-shader-new = Le fichier sera créé à l'enregistrement.
settings-invalid = Vérifie la valeur et son format.
settings-source-mod = Fichier de langue de l'auteur
settings-source-file = Commentaire du fichier
settings-source-key = Modivi a déduit le nom de la clé.
settings-source = Origine du nom
settings-tip-text = Conseil Modivi · Ouvre le fichier en mode texte pour voir tes modifications.
settings-external = Fichier modifié ou indisponible. Ton brouillon reste dans cette fenêtre.
settings-initial = À l'ouverture
settings-on-disk = Dans le fichier
settings-draft = Brouillon
settings-compare = Comparer les versions
settings-take-disk = Abandonner mes modifications du fichier
settings-keep-mine = Appliquer mes valeurs
settings-no-merge = La fusion est risquée. Copie le texte utile avant d'abandonner ton brouillon.
settings-old-copy = La copie valide peut être antérieure aux dernières modifications. Vérifie-la avant le remplacement.
settings-files-changed = Fichiers modifiés · { $n }
settings-files-tip = Choisis les fichiers à l'étape suivante. Les autres modifications restent dans l'éditeur.
