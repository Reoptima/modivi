versions-title = Versions de « { $name } »

versions-hint = Clique sur une version pour voir ce qu'elle a de nouveau. Si la nouvelle pose problème, tu peux revenir à la précédente.
    .new = Clique sur une version pour voir ce qu'elle apporte. « Conseillée » est celle que pose le bouton « { catalog-install } ».

versions-changes = Changements dans { $version }
versions-author = D'après les notes de l'auteur
versions-pending = Avant le remplacement, Modivi vérifiera le fichier et les mods actifs.
versions-choose = Choisir { $version }…
versions-loading = Je cherche quelles versions existent…

versions-failed = Ça n'a pas marché : { $error }

versions-none = Modrinth n'a aucune version pour ton jeu.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Certains mods risquent de ne pas fonctionner avec l'ancienne version, même si la vérification ne détecte aucun problème.
versions-unknown-file = Impossible de vérifier « { $name } » sur Modrinth. Le mod ne peut pas être remplacé sans cette vérification.
versions-unchecked = Compatibilité non confirmée. Vérifie ta connexion à Modrinth, la version du jeu, la variante du mod et le canal de mise à jour. Le fichier reste inchangé.
versions-changed = Le jeu ou ses fichiers ont changé. Relance la vérification et choisis de nouveau la version.
versions-requires = { $what ->
        [version] « { $name } » a besoin du mod « { $mod } », précisément en version { $version }.
        [other] « { $name } » a besoin d'une version précise du mod « { $mod } ». Impossible de savoir laquelle.
        [mod] « { $name } » a besoin du mod « { $mod } », et il n'est pas parmi les mods activés.
       *[nothing] « { $name } » a besoin d'un autre mod de Modrinth. Impossible de savoir son nom.
    }

versions-newer = Plus récentes que la tienne · { $n }

versions-now = Installée en ce moment

versions-older = Plus anciennes

versions-beta = bêta
    .tip = Une version d'essai : l'auteur la vérifie encore, elle peut avoir des bugs.

versions-alpha = alpha
    .tip = Une version d'essai précoce : l'auteur vient de commencer à la vérifier, elle peut souvent avoir des bugs.

versions-row = { $version }{ $tag }, { $date }

versions-brings = Ce qui est nouveau si tu passes à { $version }

versions-takes = Ce qui disparaît si tu reviens à { $version }

versions-own = Les nouveautés de { $version }

versions-is-now = Cette version est installée en ce moment

versions-update = Mettre à jour vers { $version }

versions-back = Revenir à { $version }…
    .tip = Celle installée maintenant ira dans la sauvegarde ; tu pourras la remettre dans « { history-title } »

versions-pin = La garder, pour que « Tout mettre à jour » n'y touche pas

versions-all = Pour ton jeu

versions-variants = { $n } { $n ->
        [one] variante
       *[other] variantes
    }

versions-advised = conseillée

versions-variant = Variante
    .pick = Cette version existe en plusieurs fichiers. Choisis celui à installer : Modivi ne sait pas lequel il te faut.
    .switch = Installer la variante « { $variant } »

versions-install = Installer cette version

versions-hold = Ne pas mettre à jour automatiquement
    .tip = { care-pin-tip } { care-pin-update-tip }
