# Textes de src/launcher/quiz.rs et quiz_view.rs. Les notes sont dans le fichier russe.

quiz-title = Choisir des mods
quiz-about = Quelques questions, et Modivi choisit des mods selon ta façon de jouer. Il n'installe que ce qui manque encore.
quiz-step = Étape { $n } sur 2 : { $name }
quiz-step-loader = Loader
quiz-step-wishes = Ce que tu veux dans le jeu
quiz-next = Suivant

quiz-loader-question = Quel loader de mods installer ?
quiz-loader-about = Le loader est ce qui fait tourner les mods. Chaque mod est fait pour son loader, donc ce choix décide des mods que tu peux installer.
quiz-mod-first = « { $name } » a besoin d'un loader de mods, et ce jeu n'en a pas encore. Installe le loader ici, puis retourne dans « { main-nav-catalog } » pour le mod.
quiz-recommended = Recommandé
quiz-count = Mods pour Minecraft { $mc } sur Modrinth : { $count }.
quiz-count-most = Le plus de mods pour Minecraft { $mc } sur Modrinth : { $count }.
quiz-site = Site { $site }
quiz-fabric-first = Sort en général le premier pour les nouvelles versions du jeu : le jour de leur sortie ou avant.
quiz-fabric-modivi = Modivi l'installe tout seul, avec Fabric API, et le retire de la même façon : en une seule entrée dans « { history-title } ».
quiz-fabric-guide = Comment l'installer et où trouver des mods
quiz-neoforge-old = NeoForge a le plus de mods pour Minecraft 1.21.1 : { $count }.
quiz-neoforge-big = Beaucoup de grands mods de technique et de magie sont faits pour lui et pour Forge : Create, Mekanism, Applied Energistics 2. Pour les nouvelles versions du jeu, ils sortent en général plus tard.
quiz-neoforge-how = S'installe avec son propre installateur, depuis le site de NeoForge. Une fois installé, Modivi le remarquera et reviendra à ces questions.
quiz-quilt = Une branche de Fabric : il fait tourner la plupart des mods Fabric, et les mods prennent chez lui Fabric API. Le loader est en bêta depuis 2022 ; Quilt a arrêté sa propre bibliothèque, QSL, en décembre 2025. Modivi l'installe tout seul.
quiz-forge = Le loader dont NeoForge s'est séparé en 2023. Surtout utile pour les anciens modpacks. S'installe avec son propre installateur, depuis son site.
quiz-forge-old = Forge a le plus de mods pour Minecraft 1.20.1 : { $count }.
quiz-more-loaders = Deux autres loaders : Quilt et Forge
quiz-no-numbers = Impossible de savoir pour l'instant combien de mods a chacun : Modrinth n'a pas répondu.
quiz-loader-bar = Loader : { $loader }

quiz-with = Vas-tu jouer avec d'autres ?
    .hint = Si c'est seulement en Solo, ne coche rien.
quiz-host = Mon monde pour des amis
    .text = Dans le jeu, c'est le bouton « Ouvrir au LAN » : tes amis te rejoignent en Wi-Fi à côté ou par Internet.
quiz-server = Sur un serveur
    .text = Un serveur de « Multijoueur ». Certains mods ne marchent là-bas que si le serveur les a aussi.
quiz-what = Qu'ajouter ?
    .hint = Tu peux en choisir plusieurs.
quiz-faster = Plus rapide
    .text = Plus d'images par seconde, un jeu plus fluide.
quiz-prettier = Plus beau
    .text = Des shaders : lumière, ombres, eau et ciel.
quiz-handier = Plus pratique
    .text = Carte, recettes, indications, inventaire.
quiz-new = Du nouveau dans le jeu
    .text = Créatures, blocs, aventures. Tes mondes vont dépendre de ces mods.

quiz-list = Ce que j'installe
quiz-group = { $wish } : { $n } sur { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish } : { $n } sur { $all }
quiz-group-none = { $wish } : rien à installer
quiz-looking = Je regarde ce qui est sorti pour Minecraft { $mc }…
quiz-looking-new = Je cherche la version du jeu qui convient et ce qui est sorti pour elle…
quiz-other-game = Il n'y a pas de { $loader } avec Fabric API pour Minecraft { $shown }, je l'installerai donc pour Minecraft { $mc }.
quiz-failed = Impossible de demander à Modrinth : { $error }
quiz-is-off = Déjà là, mais désactivé : je l'active
quiz-taken = Déjà là : { $name }
quiz-refused = Ne s'entend pas avec « { $name } »
quiz-not-out = Pas encore sorti pour { $mc }
quiz-unasked = Impossible de le savoir auprès de Modrinth
quiz-needs-shaders = Il faut Iris : sans lui, le shader ne s'affichera pas
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Ce qu'est « { $name } » : description et images
quiz-none-out = Les mods de cet ensemble ne sont pas encore sortis pour { $loader } { $mc }.
quiz-speed-page = Ce que tu peux faire d'autre : « { speed-title } »
quiz-already = Déjà là : { $names }
quiz-who-host = seulement chez toi
    .tip = Tes amis n'ont pas besoin de l'installer : ils te rejoignent sans ce mod.
quiz-who-all = nécessaire pour tous
    .tip = Ne marche que si tous ceux qui jouent ensemble l'ont, et le serveur aussi.
quiz-server-about = Les mods de vitesse, de carte et de recettes sont acceptés sur n'importe quel serveur. Les mods avec de nouveaux blocs doivent être les mêmes que sur le serveur : la vérification du serveur te le montrera.
quiz-new-about = Il existe des milliers de mods comme ça, et mieux vaut les choisir toi-même. Dans « { main-nav-catalog } », il y a les rubriques « { ui-category-adventure } », « { ui-category-mobs } », « { ui-category-worldgen } » et « { ui-category-decoration } ».
quiz-new-find = Ouvrir « { main-nav-catalog } »
quiz-api = Et Fabric API, la base dont presque tous les mods Fabric ont besoin.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Base
quiz-api-row = Presque tous les mods Fabric en ont besoin : beaucoup ne démarrent pas sans elle.
quiz-nothing-asked = Coche ce que tu veux dans le jeu.

quiz-mod-iris = Affiche les shaders et fonctionne avec Sodium.
quiz-mod-oculus = Affiche les shaders dans un jeu avec Forge.
quiz-mod-complementary = Un shader : lumière douce, ombres, eau et nuages. Il s'active tout de suite ; tu peux le désactiver dans la liste « { pages-tab-shaders } ».
quiz-mod-lights = Une torche en main éclaire autour de toi, pas seulement une torche posée.
quiz-mod-minimap = Une petite carte dans le coin de l'écran.
quiz-mod-worldmap = Une grande carte de tout ce que tu as déjà exploré.
quiz-mod-jei = Les recettes de tous les objets : ce qui se fabrique avec quoi.
quiz-mod-jade = Une indication en haut de l'écran : quel bloc ou quelle créature est devant toi.
quiz-mod-appleskin = Montre à quel point la nourriture rassasie.
quiz-mod-mousetweaks = Déplacer les objets de l'inventaire plus vite, à la souris et à la molette.
quiz-mod-zoomify = Zoomer comme avec une longue-vue, sur une seule touche.
quiz-mod-e4mc = Donne à ton monde une adresse par laquelle tes amis te rejoignent par Internet, sans régler la box. La connexion passe par les serveurs de l'auteur du mod.
quiz-mod-voice = La voix avec ceux qui jouent dans ton monde. Marche dans un monde ouvert au LAN en Wi-Fi à côté ; la voix ne passe pas par e4mc. Pas coché tout seul : coche-le si tu veux parler à la voix.
quiz-server-jei = Sur un serveur, les recettes ne s'affichent que si JEI y est installé aussi.
quiz-server-minimap = Certains serveurs n'autorisent pas à afficher les autres joueurs et les créatures sur la carte.

quiz-bar-first = Installe d'abord { $loader }
quiz-by-hand = Télécharge l'installateur depuis le site de { $loader }, ouvre-le, choisis { common-install-client } et confirme. L'installateur est un fichier .jar ; s'il ne s'ouvre pas, il n'y a pas Java sur l'ordinateur, et il vaut mieux choisir Fabric. Une fois le loader installé, Modivi le remarquera et ouvrira cette liste.
quiz-pick-fabric = Choisir Fabric

quiz-bar = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } pour { $loader } et Minecraft { $mc }
quiz-install = Installer { $n } { $n ->
        [one] mod
       *[other] mods
    }
    .tip = Tout s'installe en une seule entrée dans « { history-title } », et s'annule de la même façon.
quiz-bar-none = Tout ce qui est coché est déjà là
quiz-see-list = Voir la liste

quiz-after = Après l'installation
    .catalog = Trouver d'autres mods
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Les mods de ces ensembles n'ajoutent ni blocs ni objets, donc tes mondes n'en dépendent pas : tu pourras désactiver n'importe lequel plus tard. Et si quelque chose ne te plaît pas, tout revient dans « { history-title } ».
quiz-ask-check = Si ces mods sont installés, le jeu risque de ne pas démarrer

quiz-other-no-loader = Cette instance n'a pas de loader de mods. C'est { $launcher } qui l'installe : dans les réglages de cette instance, ou dans une nouvelle instance avec Fabric. Une fois le loader là-bas, reviens ici et Modivi choisira des mods.
quiz-has-loader = Loader : { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = C'est { $launcher } qui change le loader, dans les réglages de l'instance.

quiz-offer = Choisir d'autres mods ?
    .text = Quelques questions, et Modivi propose des mods pour la vitesse, l'apparence, le confort et le jeu entre amis. Il n'installe que ce qui manque encore.
    .later = Pas maintenant
    .never = Ne plus demander

quiz-ask-new = Commencer à jouer avec des mods ?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Installer { $n } { $n ->
        [one] mod
       *[other] mods
    } ?
quiz-ok = Installer
quiz-ask-what = Modivi va installer { $loader } { $version } pour Minecraft { $mc } et ajouter la configuration « { $name } » au launcher. Le launcher la choisira tout seul.
quiz-ask-download = Le jeu { $mc } lui-même, le launcher le télécharge quand tu cliques sur « { starter-play } », donc le premier lancement sera plus long que d'habitude.
quiz-ask-close = Ferme avant le launcher Minecraft : un launcher ouvert ne verra pas la nouvelle configuration.
quiz-ask-open = Le launcher Minecraft est ouvert en ce moment. Ferme-le, puis clique sur « { quiz-ok } ».
quiz-mod-menu = Un bouton « Mods » dans le menu du jeu, avec tous les mods et leurs réglages.
