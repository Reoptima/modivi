# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Recherche
    .tip = Trouve n'importe quoi : une page, un mod ou un de ses réglages ({ $keys })
search-hint = Que cherches-tu ? Une page, un mod ou un réglage
search-start = Par exemple : « rame », « Sodium », « brouillard » ou « annuler ».
search-nothing = Rien trouvé. Essaie un autre mot, ou cherche sur Modrinth.
search-reading = Je lis les réglages des mods…
search-layout = On dirait qu'une autre disposition du clavier était active. Je cherche « { $query } ».
search-group-places = Pages et actions
search-group-items = Installé
search-more = Encore { $n } : afficher
search-modrinth = Chercher « { $query } » sur Modrinth
    .sub = De nouveaux mods pour ton jeu
search-keys-pick = choisir
search-keys-open = ouvrir
search-keys-close = fermer
search-key-enter = Entrée
search-key-esc = Échap
search-kind = { $kind ->
    [pack] Pack de ressources
    [shader] Shader
    [datapack] Pack de données
    [plugin] Plugin
    [library] Bibliothèque
   *[mod] Mod
}
search-off = désactivé
search-on-value = oui
search-off-value = non

## Where each place is in the window: under its name

search-spot-menu = Menu
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Mon jeu : peut-on jouer ?
    .words = accueil principal vérification problèmes erreurs tout réparer prêt mondes puis-je jouer
search-go-mods = Mes mods
    .words = modpack liste installés activer désactiver retirer supprimer bibliothèques aides
search-go-updates = Mises à jour
    .words = tout mettre à jour nouvelles versions dépassés { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Mods désactivés
    .words = éteints coupés ne marchent pas
search-go-packs = { pages-tab-packs }
    .words = textures texture packs resource packs images sons
search-go-shaders = { pages-tab-shaders }
    .words = ombres lumière graphismes joli Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapacks mondes
search-go-catalog = { main-nav-catalog }
    .words = nouveaux mods catalogue télécharger installer ajouter Modrinth packs de ressources shaders
search-go-crashes = { main-nav-crashes }
    .words = plante crash se ferme ne démarre pas ne se lance pas erreur cassé
search-go-more = { main-nav-more }
    .words = autre reste menu
search-go-upgrade = { pages-tab-upgrade }
    .words = mettre à jour le jeu changer de version Minecraft
search-go-speed = { speed-title }
    .words = lag rame ramer lent saccades fps accélérer performances optimiser distance de rendu Sodium Lithium mémoire RAM
search-go-keys = { keys-title }
    .words = commandes contrôles raccourcis boutons conflit même touche deux actions réassigner
search-go-server = { more-server }
    .words = serveur multijoueur rejoindre se connecter puis-je entrer mods du serveur
search-go-own-server = { own_server-title }
    .words = serveur à moi mon serveur dossier du serveur server.properties eula mods du serveur synchroniser synchronisation Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = donner envoyer enregistrer fichier mrpack image Wi-Fi exporter liste des mods
search-go-take = Prendre le modpack de quelqu'un
    .words = recevoir importer ouvrir fichier mrpack image Wi-Fi ami
search-go-world = { world_share-title }
    .words = partager un monde envoyer un monde enregistrer un monde carte ami
search-go-history = { history-title }
    .words = historique des modifications annuler revenir en arrière restaurer sauvegarde ce qui a changé
search-go-cleaning = { space-title }
    .words = espace disque libérer nettoyer supprimer ancien sauvegardes journaux rapports cache
search-go-access = { access-title }
    .words = accessibilité grand texte police petit mal lisible contraste contraste élevé narrateur lecteur d'écran NVDA animation mouvement notifications messages
search-go-settings = Paramètres de Modivi
    .words = options programme bêta versions
search-go-memory = { setup-memory-title }
    .words = RAM Go gigaoctets pas assez de mémoire allouer
search-go-language = Langue
    .words = langue de la fenêtre traduction français anglais
search-go-update = Version et mises à jour de Modivi
    .words = mettre à jour Modivi chercher des mises à jour version numéro de version quelle version bêta nouvelle
search-go-playful = { setup-playful }
    .words = animations animation mouvement amusant vivant rebond étincelles coches désactiver les animations
search-go-festive = { setup-festive }
    .words = fêtes nouvel an hiver neige noël enlever la neige désactiver
search-go-card = { setup-card-title }
    .words = carte graphique gpu nvidia geforce rtx intel amd radeon 3d fluide batterie
search-go-parts = { setup-parts }
    .words = téléchargement télécharger lent bloqué figé coupe ne télécharge pas en morceaux
search-go-folder = { more-folder }
    .words = ouvrir le dossier .minecraft explorateur fichiers
search-go-tune = { settings-all-title }
    .words = configs config options des mods réglages des shaders
search-go-tour = { setup-tour-title }
    .words = aide comment utiliser astuces tutoriel où est
search-go-play = Jouer
    .words = lancer le jeu démarrer launcher commencer
search-go-check = Revérifier
    .words = vérifier à nouveau encore actualiser vérifier les mods
search-go-quiz = { quiz-title }
    .words = questionnaire choisir quoi installer commencer à jouer avec des mods ensemble de départ Fabric NeoForge loader mods pour amis shaders carte
search-go-tips = { tour-tips }
    .words = conseils aide visite tutoriel groupes plus monde carte
search-go-news = { tour-news }
    .words = nouveautés article quoi de neuf fonctions captures version à propos
search-go-support = { support-title }
    .words = soutenir aider étoile github lien partager don donner faire un don ko-fi kofi patreon idée proposer avis
search-go-game = Choisir le jeu
    .words = version du jeu configuration installation launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = IA intelligence artificielle claude chatgpt codex mcp connecter
search-go-wait = { setup-wait-title }
    .words = attendre attente secondes minuteur compte à rebours supprimer tout de suite bouton ne plus attendre

search-at-tip = Tape @ et le nom d'un mod pour chercher seulement dedans.
search-no-mod = Aucun mod installé ne s'appelle « { $name } ».
search-mod-nothing = Rien trouvé dans ce mod. Essaie un autre mot.
