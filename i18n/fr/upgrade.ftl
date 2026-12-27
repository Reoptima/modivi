
upgrade-loading = Je cherche quelles versions du jeu existent…

upgrade-error = Ça n'a pas marché : impossible d'obtenir la liste des versions – { $error }


upgrade-newest = Tu as déjà la version la plus récente du jeu ({ $version }) – il n'y a rien à vérifier.

upgrade-target = Nouvelle version :

upgrade-check = Vérifier

upgrade-snapshots = afficher les versions de test

upgrade-snapshots-tip = Les snapshots et les pré-versions : elles sortent avant la vraie version

upgrade-ok = Tu peux passer à { $version }

upgrade-ok-text = Pour { $out } { $out ->
        [one] mod
       *[other] mods
    }, il y a déjà des versions pour elle{ $likely ->
        [0] {""}
        [1] , un autre se lancera sûrement tel quel
       *[other] , les { $likely } autres se lanceront sûrement tels quels
    }.

# In place of it when there are no mods.
upgrade-ok-none = Il n'y a pas de mods dans ce jeu : rien à vérifier.
upgrade-wait = Tous les mods ne sont pas prêts pour Minecraft { $version }

upgrade-wait-text = Déjà sortis : { $out } sur { $all }{ $likely ->
        [0] {""}
        [one] , { $likely } de plus se lancera sûrement tel quel
       *[other] , { $likely } de plus se lanceront sûrement tels quels
    }. { $wait } { $wait ->
        [one] mod ne se lancera
       *[other] mods ne se lanceront
    } pas encore : tu peux attendre – ou passer sans { $wait ->
        [one] lui, je le désactiverai
       *[other] eux, je les désactiverai
    }.

upgrade-go-title = Passer à { $version }

upgrade-go-about = Je mets à jour ce qui est déjà sorti, je désactive ce qui ne se lancera pas là-bas et je change la version du launcher. Je te montre d'abord et je te demande ; tout se remet en un bouton.

upgrade-go-no-loader = Il n'y a pas encore de { $loader } pour { $version } – tu ne peux pas encore passer.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = En un bouton, Modivi ne fait passer que les jeux avec Fabric ou Quilt, et celui-ci n'a pas de chargeur de mods. Choisis simplement { $version } dans le launcher.
upgrade-go-only-fabric-quilt = Je ne sais passer en un bouton qu'à partir de Fabric et Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Cette version du jeu semble avoir été réglée à la main. Je ne la change pas moi-même : ce qui y a été ajouté serait perdu. L'installateur de { $loader } met une nouvelle version à côté dans le launcher, et celle-ci reste.
upgrade-go-theirs = C'est { $launcher } qui change la version de ce jeu, dans les paramètres de l'instance. Tu pourras ensuite mettre à jour ici les mods pour la nouvelle version. C'est aussi là qu'on en crée une nouvelle à côté.

upgrade-go-prism = C'est { $launcher } lui-même qui change la version de cette instance. Mais Modivi peut en installer une nouvelle à côté, avec { $version } et tes mods.
upgrade-go-beside = { beside-way }…
upgrade-go = Passer à { $version }…

upgrade-bar-tip = Vert : déjà sortis ; bleu : se lanceront sûrement ; orange : pas encore ; gris : on ne sait pas

upgrade-library = bibliothèque
upgrade-held = a besoin de { $library }, pas encore sorti

upgrade-version = version { $version }

upgrade-packs = Packs de ressources : de nouvelles versions sont sorties pour { $ok } sur { $all } (les packs marchent souvent sans mise à jour).

upgrade-shaders = Shaders : de nouvelles versions sont sorties pour { $ok } sur { $all } (les packs marchent souvent sans mise à jour).

upgrade-ready-out = déjà sortis
    .sub = il y a des versions pour elle
    .about = Déjà sortis : ils ont leurs versions pour la nouvelle version

upgrade-ready-likely = sûrement
    .sub = se lanceront tels quels
    .about = Se lanceront sûrement : l'auteur n'a pas interdit les nouvelles versions, mais ce n'est pas certain

upgrade-ready-not-yet = pas encore
    .sub = ne se lanceront pas encore
    .about = Pas encore sortis : ils ne se lanceront pas, on attend de nouvelles versions

upgrade-ready-unknown = inconnu
    .sub = pas sur Modrinth
    .about = Inconnu : ils ne sont pas sur Modrinth – regarde sur le site de l'auteur

upgrade-switch = Passer à Minecraft { $mc } ?
    .ok = Passer à { $mc }

upgrade-switch-test = C'est une version de test du jeu : elle a souvent des bugs, et il y a rarement des mods pour elle.

upgrade-switch-worlds = Dans { $place }, il y a des choses venant de mods qui n'existent pas encore pour { $mc }. N'y entre pas dans la nouvelle version tant que ces mods ne sont pas sortis – sinon leurs choses y disparaîtront pour toujours.

upgrade-switch-up = Mettre à jour
    .card = je mets à jour
    .short = il y a des versions pour elle
    .about = Je télécharge sur Modrinth les versions faites pour { $mc }. Les anciens fichiers vont dans la sauvegarde.

upgrade-switch-keep = Garder
    .card = je garde
    .short = se lanceront sûrement
    .about = Je ne touche pas à ces mods – pour chacun, c'est écrit pourquoi. Ils se lanceront sûrement tels quels, mais ce n'est pas certain.

upgrade-switch-off = Désactiver
    .card = je désactive
    .short = ne se lanceront pas encore
    .about = Il n'y a pas encore de nouvelles versions, et les anciennes ne se lanceront pas dans le nouveau jeu. Les fichiers restent : tu les activeras quand elles sortiront. Si tu décoches un mod, il reste activé – et le jeu ne se lancera sûrement pas avec lui.

upgrade-switch-kept = { $name } – { $why }
upgrade-switch-held = { $name } – a besoin de { $library }, pas encore sorti
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } – nouveau mod, sans lui ne marche pas : { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Vérifiés en partie, une partie du fichier n'a pas pu être lue à l'avance : { $names }

upgrade-step-worlds =
    Je copie
    les mondes
    .tip = Avant le passage, je copie les mondes cochés. Si une seule copie échoue, le passage ne commence pas.
upgrade-step-loader =
    { $name } { $loader }
    pour { $mc }
    .tip = J'installe le chargeur de mods pour la nouvelle version et j'y fais passer ta configuration du launcher. La mémoire et ses autres réglages restent.

upgrade-step-mods =
    Mise à jour
    et mods désactivés
    .tip = Je télécharge les nouvelles versions seulement sur Modrinth et je les vérifie. Je ne supprime rien : les anciens fichiers vont dans la sauvegarde, les désactivés restent dans le dossier.

upgrade-step-play =
    « Jouer » –
    le launcher télécharge le jeu
    .tip = Le jeu { $mc } lui-même, c'est le launcher qui le télécharge quand tu cliques sur « Jouer ». Ça prend quelques minutes.

upgrade-step-undo =
    Tu as changé d'avis ?
    « { windows-undo } »
    .tip = Tout revient en un bouton dans « { history-title } ». Les mondes déjà ouverts dans la nouvelle version reviennent des copies faites avant le passage.

upgrade-window-how = COMMENT ÇA SE PASSE

upgrade-window-mods = CE QUI ARRIVE AUX MODS


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
