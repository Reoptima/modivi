
page-downloads = { $count } { $n ->
        [one] téléchargement
       *[other] téléchargements
    }

page-news-loading = Je charge ce qui est nouveau…

page-news-error = Ça n'a pas marché : impossible de charger les changements – { $error }

page-news-none = L'auteur n'a pas écrit ce qui a changé.

page-news-empty = Sans description.

page-news-more = Et { $n } { $n ->
        [one] version plus ancienne
       *[other] versions plus anciennes
    } – elles sont sur la page du mod sur Modrinth.

page-author = par { $name }

page-remove-tip = Le fichier ira dans la sauvegarde – tu peux le remettre dans « { history-title } »

page-versions-tip = Installer une autre version, par exemple revenir à la précédente
page-versions-new-tip = Choisir une version avant de l'installer
page-variant-gone = { $version } est sortie, mais sans la variante « { $variant } » : celle-ci ne se mettra donc pas à jour toute seule
    .pick = Choisir une variante

page-settings = Réglages

page-on = Activé · version { $version }

page-off = Désactivé · version { $version }

page-on-bare = Activé

page-off-bare = Désactivé

page-newer = Nouvelle version : { $version }
page-fits = Compatible avec { $game }
page-fits-not = Pas de version pour ton jeu : { $game }

page-not-on-modrinth = Ce fichier n'est pas sur Modrinth, donc il n'y a ici ni images ni description venant du site.

page-find-like = Chercher un mod semblable sur Modrinth
    .tip = Je chercherai le nom du fichier dans « { main-nav-catalog } »

page-spare = C'est une copie en trop

page-spare-text = À côté, il y a le même mod en version { $version }, et le jeu n'en prend qu'un. Mieux vaut retirer celui-ci – avec le bouton « Retirer » en haut.

page-requirements = Prérequis de { $version }
page-fact-sides = Où il sert

page-fact-series = Série

page-fact-addon-to = Extension de

page-fact-addons = Extensions

page-fact-needed-by = Nécessaire pour

page-fact-requires = Lui-même demande

page-fact-world = Monde

page-fact-file = Fichier

page-fact-id = ID

page-fact-license = Licence

page-modrinth = Page sur Modrinth

page-details = Plus de détails

page-all = Tout afficher ({ $n })

page-fewer = Afficher moins

page-open-tip = Ouvrir la page de ce mod

page-mark-title = Où l'afficher

page-mark-auto = Modivi décide

page-mark-mods = { pages-tab-mods }

page-mark-libraries = { pages-tab-libraries }

page-reveal = Montrer le fichier
    .tip = Ouvre le dossier où se trouve ce fichier

page-news = Ce qui est nouveau dans { $version } (tu as { $have })

page-loading = Je charge la description et les images…

page-error = La description de Modrinth n'a pas pu se charger : { $error }
