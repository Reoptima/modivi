answers-fix = Résoudre un problème
answers-install = Installer et régler les mods
answers-files = Mondes, fichiers et graphismes
answers-more = Multijoueur et commandes
answers-empty = Aucun résultat. Essaie un seul mot comme « plantage », « annuler » ou « touche ».
answers-blocked = Ferme l'aide et termine les modifications en cours avant de changer de page.
answers-walk = Découvrir Modivi
answers-noqueue = La file est vide. La progression apparaîtra à la prochaine installation.
answers-results = Questions correspondantes
answers-tip = À savoir
answers-glossary = Dans le glossaire
answers-back = Retour à la liste
answers-stop = comment pourquoi je mon ma mes le la les de du des un une à en pas jeu mod mods ne pour est que faire quand il

answers-crash = Pourquoi le jeu ne démarre-t-il pas ?
    .words = { main-nav-crashes } plantage crash lancement erreur minecraft plante ferme
    .answer = Vérifie les erreurs dans « { main-nav-home } ». Si Minecraft s'est fermé, regarde le dernier plantage.
    .steps = Clique sur « { main-refresh } ». Compare la version du jeu et le chargeur aux exigences du mod.
        Dans « { main-nav-crashes } », compare l'heure aux dernières modifications. Après une mise à jour, consulte « { history-title } ».
    .note = Modivi analyse les rapports et journaux locaux. Certains échecs ne laissent aucune trace. Dans ce cas, vérifie la configuration choisie. Masquer l'alerte sur l'accueil ne supprime pas le rapport.
    .open = { tour-open } · { main-nav-crashes }

answers-undo = Comment retrouver une ancienne version d'un mod ?
    .words = { history-title } annuler mise jour restaurer sauvegarde précédente retour
    .answer = Si Modivi a gardé une copie lors de la mise à jour, tu peux récupérer tous les fichiers de ce changement.
    .steps = Ferme Minecraft. Dans « { history-title } », ouvre la mise à jour et vérifie les versions et fichiers.
        Clique sur la flèche « { history-undo } » et confirme. La restauration figure aussi dans l'historique.
    .note = Annule d'abord les changements plus récents des mêmes fichiers pour éviter les doublons. Sans copie, consulte « { pages-other-versions } » sur la page du mod.
    .open = { tour-open } · { history-title }

answers-library = Pourquoi faut-il un autre mod ?
    .words = { main-nav-build } dépendance bibliothèque manque requis fabric api
    .answer = Une bibliothèque fournit du code commun à plusieurs mods, le plus souvent sans effet visible dans le jeu.
    .steps = Ouvre le mod dans « { main-nav-build } ». Compare « { page-fact-requires } » au téléchargement proposé.
        Dans « { pages-tab-libraries } », ouvre la bibliothèque. « { page-fact-needed-by } » indique qui en dépend.
    .note = Si elle manque, cherche dans « { main-nav-home } » une solution adaptée au jeu et au chargeur.
    .open = { tour-open } · { main-nav-build }

answers-queue = Comment reprendre un téléchargement bloqué ?
    .words = { queue-title } file attente pause interruption réessayer réseau
    .answer = La barre indique si la file attend la fermeture du jeu ou une connexion.
    .steps = Ouvre « { queue-more } ». Selon le message, ferme Minecraft ou rétablis la connexion.
        Après une pause, clique sur « { queue-go-on } ». En cas d'échec, relance la tâche si possible.
    .note = Seules les opérations en échec sont reprises. Les fichiers installés restent en place.
    .open = { tour-open } · { queue-title }

answers-speed = Comment gagner des FPS ?
    .words = { speed-title } lent rame saccades lag performances mémoire RAM
    .answer = Réduire la distance d'affichage diminue la charge graphique.
    .steps = Dans « { main-nav-more } », ouvre « { speed-title } » et regarde la recommandation sous « { speed-distance } ».
        Applique les valeurs ou clique sur « { speed-install } » près d'un mod compatible. Compare après redémarrage.
    .note = Si aucune distance ne s'affiche, lance et ferme le jeu une fois. Annule via « { history-title } ».
    .open = { tour-open } · { speed-title }

answers-issues = Ce plantage est-il connu ?
    .words = { main-nav-crashes } github auteurs bug erreur similaire signalement
    .answer = Pour certains plantages, Modivi recherche des signalements similaires sur GitHub. Si le chargeur refuse le démarrage, Modivi analyse le journal local sans consulter GitHub.
    .steps = Ouvre « { main-nav-crashes } ». La recherche est automatique pour les cas actuels. Pour les anciens, utilise « { pages-authors-search } » si proposé.
        Ouvre un résultat et compare l'erreur et les versions. Une ressemblance ne prouve pas la cause.
    .note = GitHub reçoit des mots de l'erreur et le nom de méthode, sans journal complet. Sans résultat, vérifie les changements récents.
    .open = { tour-open } · { main-nav-crashes }

answers-game = Comment changer de configuration Minecraft ?
    .words = { games-title } profil dossier lanceur prism modrinth disparus
    .answer = La configuration détermine les mods, mondes et sauvegardes affichés.
    .steps = Si plusieurs configurations existent, clique sur le nom du jeu au-dessus de « { main-play } ». Vérifie le launcher et la version.
        Choisis « { games-show } » sur la bonne ligne, puis vérifie « { main-nav-build } ».
    .note = Si elle manque, crée-la dans le launcher et clique sur « { games-again } ».
    .open = { tour-open } · { games-title }

answers-quiz = Quels mods choisir pour commencer ?
    .words = { quiz-title } débutant premiers chargeur fabric forge
    .answer = La sélection tient compte de ta version et de tes objectifs.
    .steps = Ouvre « { quiz-title } ». Si nécessaire, choisis un chargeur puis « { quiz-next } ».
        Coche par exemple « { quiz-faster } », vérifie la liste et confirme l'installation avec « { quiz-ok } ».
    .note = Sans suggestion, vérifie la connexion à Modrinth ou ouvre « { main-nav-catalog } ».
    .open = { tour-open } · { quiz-title }

answers-catalog = Comment installer un mod par son nom ?
    .words = { main-nav-catalog } catalogue télécharger chercher modrinth filtres
    .answer = Le catalogue propose des versions adaptées au jeu.
    .steps = Dans « { main-nav-catalog } », saisis le nom, appuie sur Entrée et lis la description.
        Clique sur « { catalog-install } ». Vérifie les fichiers supplémentaires avant de confirmer. Consulte ensuite « { main-nav-build } ».
    .note = Aucun résultat ? Essaie « { catalog-reset } » et vérifie « { catalog-hide } ». Le mod n'est peut-être pas encore sorti pour ton chargeur.
    .open = { tour-open } · { main-nav-catalog }

answers-mods = Comment désactiver un mod sans supprimer le fichier ?
    .words = { main-nav-build } activer enlever supprimer installé jar mise jour
    .answer = Le fichier reste sur le disque et le jeu l'ignore au prochain lancement.
    .steps = Dans « { main-nav-build } », désactive l'interrupteur du mod et lis les avertissements sur les mondes.
        Retrouve-le sous « { pages-show-off } » pour le réactiver. Sa page propose aussi « { pages-other-versions } ».
        Pour les mises à jour, choisis « { pages-show-updates } ». Lis les nouveautés avant l'installation.
    .note = N'ouvre pas un monde qui en dépend. Ses blocs et objets pourraient disparaître définitivement.
    .open = { tour-open } · { main-nav-build }

answers-upgrade = Puis-je mettre Minecraft à jour sans perdre mes mods ?
    .words = { pages-tab-upgrade } compatibilité changer version migration
    .answer = Vérifie les versions disponibles sans rien installer.
    .steps = Dans « { main-nav-more } », ouvre « { pages-tab-upgrade } », choisis la version et clique sur « { upgrade-check } ».
        Examine les mods qui seraient désactivés. Attends si un monde en dépend.
    .note = Avec un launcher tiers, change la version dans ce launcher.
    .open = { tour-open } · { pages-tab-upgrade }

answers-tune = Comment trouver un réglage de mod ?
    .words = { settings-all-title } config option paramètre modifier enregistrer recherche
    .answer = Recherche un nom, une clé ou un mot de la description.
    .steps = Dans « { settings-all-title } », saisis le mot dans « { settings-search } » et choisis le résultat.
        Modifie la valeur, clique sur « { settings-save } » et vérifie les changements avant de confirmer.
    .note = Essaie la clé d'origine. Si le fichier manque, lance le jeu une fois avec le mod.
    .open = { tour-open } · { settings-all-title }

answers-map = Comment afficher la carte de mon monde ?
    .words = { main-nav-home } sauvegarde terrain carte 3d dimension
    .answer = La carte utilise les zones enregistrées sur cet ordinateur.
    .steps = Dans « { main-nav-home } », sélectionne un monde sous « { pages-home-worlds } ».
        Dans « { world-tab-map } », choisis une dimension et zoome. Ouvre « { world_map-3d } » pour voir le relief.
    .note = Les zones inexplorées peuvent rester vides. Si le monde manque, vérifie la configuration et le dossier du jeu.
    .open = { tour-open } · { main-nav-home }

answers-trim = Comment réduire la taille d'un monde ?
    .words = { main-nav-home } élaguer supprimer terrain chunks régions
    .answer = Les constructions des zones supprimées disparaissent. Le terrain sera régénéré à la prochaine visite.
    .steps = Ferme le jeu. Ouvre le monde dans « { main-nav-home } », puis « { world-tab-trim } ». Vérifie chaque dimension.
        Protège les constructions avec « { world_trim-tool-keep } ». Clique sur « { world_trim-go } » et vérifie avant de confirmer.
    .note = La copie dans « { history-title } » permet d'annuler et occupe encore de l'espace. Sa suppression est définitive.
    .open = { tour-open } · { main-nav-home }

answers-disk = Comment libérer de l'espace disque ?
    .words = { space-title } nettoyage cache sauvegardes supprimer plein
    .answer = Regarde d'abord ce qui prend de la place. Commence par les anciens journaux dont tu n'as plus besoin.
    .steps = Dans « { space-title } », attends le calcul et repère « { space-free-title } ».
        Vérifie le groupe avant « { common-delete-forever } ». Clique sur « { space-again } » pour voir le résultat.
    .note = Ferme le jeu si un fichier est occupé. Une copie supprimée ne revient pas : tu ne pourras plus annuler ces changements.
    .open = { tour-open } · { space-title }

answers-packs = Comment installer un pack de ressources ZIP ?
    .words = { pages-tab-packs } textures sons archive
    .answer = Modivi copie et active le pack en conservant l'original.
    .steps = Ferme le jeu. Dans « { main-nav-build } », choisis « { pages-tab-packs } » puis « { pages-build-file-pack } ».
        Sélectionne le ZIP et confirme. Vérifie les textures ou les sons au lancement.
    .note = Si le fichier est inconnu, vérifie que pack.mcmeta est à la racine du ZIP. Annule via « { history-title } ».
    .open = { tour-open } · { pages-tab-packs }

answers-shaders = Comment activer un shader ?
    .words = { pages-tab-shaders } ombres lumière iris graphismes zip
    .answer = Il faut un mod compatible comme Iris. Un seul pack peut être actif.
    .steps = Ferme le jeu. Dans « { main-nav-build } », ouvre « { pages-tab-shaders } » puis « { pages-build-file-shader } ».
        Confirme le ZIP, vérifie l'interrupteur du pack et lance le jeu.
    .note = Aucun effet ? Vérifie Iris et le chargeur. Désactive le shader pour comparer les FPS.
    .open = { tour-open } · { pages-tab-shaders }

answers-data = Où activer un pack de données ?
    .words = { pages-tab-datapacks } datapack zip recettes monde
    .answer = Chaque monde a ses packs, activés dans Minecraft.
    .steps = Dans « { main-nav-build } », ouvre « { pages-tab-datapacks } » et vérifie le monde associé au fichier.
        Choisis le pack à la création du monde. Sinon, utilise /datapack list si les commandes sont autorisées.
    .note = Déposer ce ZIP dans Modivi ne l'installe pas. Vérifie le dossier datapacks du monde.
    .open = { tour-open } · { pages-tab-datapacks }

answers-share = Comment envoyer un modpack à un ami ?
    .words = { sharing-title } partage recevoir wifi code fichier image mrpack
    .answer = Utilise le même Wi-Fi ou envoie un fichier ou une image par messagerie.
    .steps = Dans « { sharing-title } », choisis « { sharing-give } ». Vérifie le contenu, clique sur « { sharing-wifi-start } » et garde le code visible.
        Sur l'autre ordinateur, choisis « { sharing-take } » puis « { sharing-take-wifi-find } ». Compare les codes et clique sur « { sharing-take-get } ».
    .note = Si les ordinateurs ne se voient pas, vérifie le réseau ou transfère un .mrpack à ouvrir avec « { sharing-take-file-choose } ».
    .open = { tour-open } · { sharing-title }

answers-server = Pourquoi la connexion au serveur échoue-t-elle ?
    .words = { server-title } rejoindre adresse port refus ami
    .answer = Compare ta version et tes mods aux indications du serveur.
    .steps = Dans « { server-title } », choisis un serveur ou saisis son adresse et clique sur « { server-address.check } ».
        Vérifie la version et les mods manquants. Refais le test après correction.
    .note = Sans réponse, vérifie adresse et port. Si la liste des mods est cachée, la version seule ne garantit pas l'accès.
    .open = { tour-open } · { server-title }

answers-keys = Comment séparer deux actions sur une touche ?
    .words = { keys-title } conflit clavier raccourci commande changer
    .answer = Réaffecte l'une des actions simultanées.
    .steps = Ferme Minecraft. Dans « { keys-title } », repère le conflit et clique sur « { keys-change-button } ».
        Appuie sur une touche libre et choisis « { keys-change-ok } ». Elle fonctionnera au prochain démarrage.
    .note = Sans réglages, lance et ferme le jeu une fois. Annule via « { history-title } ».
    .open = { tour-open } · { keys-title }

answers-setup = Comment masquer les mises à jour bêta ?
    .words = { setup-title } modivi langue thème apparence canal alpha options
    .answer = Le canal détermine les suggestions futures sans modifier les fichiers installés.
    .steps = Ouvre « { setup-title } » avec la roue dentée et choisis « { pages-tab-mods } ». Pour la langue et le thème, ouvre « { setupflow-look } ».
        Sous « { setup-channel-title } », choisis « { setup-channel-release } » puis « { setupflow-apply } » pour ne voir que les versions stables au prochain contrôle.
    .note = Si une mise à jour disparaît, elle est peut-être en bêta. Attends ou rétablis le canal précédent.
    .open = { tour-open } · { setup-title }

answers-access = Comment agrandir le texte et réduire les animations ?
    .words = { access-title } police zoom mouvement contraste accessibilité
    .answer = Modivi a ses propres réglages d'affichage.
    .steps = Dans « { main-nav-more } », ouvre « { access-title } ». Augmente « { access-text } » et vérifie la lecture.
        Active « { access-calm } ». Essaie « { access-contrast } » si le texte se distingue mal.
    .note = Si les animations ne reviennent pas, vérifie les effets du système.
    .open = { tour-open } · { access-title }

answers-search = Comment accéder rapidement à une page ?
    .words = { search-button } recherche ctrl k loupe fichier raccourci
    .answer = La recherche globale trouve pages, mods et réglages. L'aide a sa propre recherche.
    .steps = Ferme l'aide. Clique sur « { search-button } » ou utilise { $keys } et saisis un mot.
        Choisis avec les flèches et valide avec Entrée. Commence par @sodium pour cibler ce mod.
    .note = Saisis trois lettres pour les réglages. Sans résultat, vérifie la configuration choisie.
    .open = { tour-open } · { search-button }
