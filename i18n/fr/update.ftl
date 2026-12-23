update-note = { $beta ->
        [0] Une nouvelle version de Modivi est sortie : { $version }
       *[other] Une version bêta de Modivi est sortie : { $version }
    }

update-note-open = Nouveautés
update-note-compact =
    { $note }
    { $button }

update-note-getting = Je télécharge Modivi { $version }… { $percent } %

update-note-ready = Modivi { $version } est téléchargé et vérifié

update-window = { $beta ->
        [0] Nouvelle version de Modivi : { $version }
       *[other] Nouvelle version bêta de Modivi : { $version }
    }

update-window-have = Tu as la { $version } en ce moment.

update-kicker = { $beta ->
        [0] Version { $version }
       *[other] Version bêta { $version }
    }

update-news-none = Ici, rien ne dit ce qui a changé.

update-go = Mettre à jour
    .tip = Je télécharge la nouvelle version depuis GitHub, je vérifie qu'elle est complète et je la mets à la place de celle-ci. Celle-ci est gardée jusqu'à ce que la nouvelle démarre.

update-later = Plus tard

update-page = Page sur GitHub
    .tip = Ouvrir cette version sur le site de GitHub

update-beta = C'est une version bêta : elle est presque terminée, mais elle a parfois des bugs. Si quelque chose casse, tu peux télécharger la version précédente depuis GitHub.

update-no-file = Il n'y a pas de fichier prêt pour ton système ici. Tu peux le prendre sur la page GitHub.

update-getting = { $done } téléchargés sur { $total }

update-cancel = { common-stop }

update-ready = C'est fait : Modivi { $version } est en place et vérifié. Redémarrer maintenant ?

update-ready-later = Sinon, cette version s'ouvrira toute seule la prochaine fois que tu lanceras Modivi.

update-restart = Redémarrer
    .busy = Attends que les changements soient terminés

update-not-now = { update-later }

update-restarting = J'ouvre Modivi { $version }…

update-error-answer = GitHub a répondu quelque chose que je ne comprends pas

update-error-busy = GitHub demande d'attendre : trop de questions viennent de cet ordinateur en ce moment. Réessaie dans une heure

update-error-sums = cette version n'a pas la liste qui sert à vérifier le fichier, et sans vérification je ne l'installe pas

update-error-damaged = le fichier téléchargé ne correspond pas à celui de GitHub : il s'est abîmé en route. Je n'ai rien changé

update-error-folder = je n'ai pas le droit de modifier les fichiers du dossier où se trouve Modivi. Télécharge la version voulue depuis la page GitHub et mets-la à la place de celle-ci

update-error-start = la version téléchargée n'a pas démarré, alors j'ai remis celle que tu avais

update-error-start-file = la version téléchargée n'a pas démarré. Celle que tu avais est ici : { $file }. Enlève « .old » de son nom et elle remarchera

update-done = C'est fait : tu as maintenant Modivi { $version }

update-news-kicker = Nouveautés de la { $version }

update-news-title = Les nouveautés de Modivi

update-news-again = Tu peux rouvrir cet article dans les paramètres.

update-news-ok = Compris

update-back-title = Revenir à la version stable { $version } ?
update-back-stays = Tes mods, tes mondes, tes réglages et tes copies restent comme ils sont. Tout ce qui figure dans « { history-title } » pourra aussi être annulé dans { $version }.
update-back-not = Ce qui n'existe que dans la version bêta n'est pas dans { $version }. Ce que tu as fait avec reste ; ces boutons et ces pages reviendront à la sortie d'une nouvelle version stable.
update-back-queue = Termine ou abandonne d'abord les changements en attente : { $version } risque de ne pas les comprendre.
update-back-go = Revenir à { $version }
    .tip = Je la télécharge depuis GitHub, je vérifie qu'elle est entière et je la mets à la place de celle-ci. Celle-ci est gardée jusqu'à ce que l'autre démarre.

update-section = Mises à jour de Modivi

update-auto = Me prévenir des nouvelles versions de Modivi

update-auto-hint = Une fois par jour, je demande à GitHub si une nouvelle version est sortie. Je ne la télécharge que si tu cliques toi-même sur « Mettre à jour ».

update-betas = Proposer aussi les versions bêta de Modivi
update-betas-hint = Les bêtas sont presque terminées, mais elles ont parfois des bugs. Sans la coche, je ne propose que les versions stables.
update-betas-stays = Modivi restera sur cette version bêta jusqu'à la sortie d'une version stable plus récente.
update-back = Revenir à la version stable { $version }
    .tip = D'abord je te dis ce qui change, et je demande
update-back-any = Revenir à la version stable

update-version = { $beta ->
        [0] Tu as la version { $version }.
       *[other] Tu as la version bêta { $version }.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Version de Modivi : { $version }
       *[other] Version de Modivi : { $version } (bêta)
    }
    .tip = Ouvrir « { update-section } »
update-check = Vérifier maintenant
    .tip = Demander à GitHub s'il y a une nouvelle version

update-found = { $beta ->
        [0] La version { $version } est sortie : voir les nouveautés
       *[other] La version bêta { $version } est sortie : voir les nouveautés
    }

update-latest = Tu as la version la plus récente.

update-latest-stable = Il n'y a pas encore de version stable plus récente.

update-news-open = Nouveautés de la version { $version }

update-check-failed = La vérification n'a pas marché : { $error }
