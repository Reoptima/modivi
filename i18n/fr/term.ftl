# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = Le client, c'est le jeu Minecraft sur l'ordinateur d'un joueur, avec lequel il entre sur le serveur. Ici, c'est ton jeu dans Modivi.
term-client-pack = Le modpack client, ce sont les mods que les joueurs installent pour entrer sur le serveur : tout ce dont le serveur a besoin, et des mods côté client pour le confort. Ici, ce sont les mods de ton jeu.
term-client-mod = Un mod côté client ne fonctionne que dans le jeu du joueur : interface, minicarte, shaders, accélération. Le serveur n'en a pas besoin, et sur le serveur il peut l'empêcher de démarrer.
term-server-mod = Un mod côté serveur ne fonctionne que sur le serveur : sauvegardes, droits des joueurs, protection des constructions. Les joueurs n'ont pas besoin de l'installer.
term-side = Le côté d'un mod, c'est l'endroit où il fonctionne : dans le client, sur le serveur, ou des deux. Il est indiqué par l'auteur du mod sur Modrinth ou dans le fichier du mod lui-même.
term-loader = Le chargeur de mods est le programme qui lance les mods : Fabric, Quilt, Forge ou NeoForge. Les mods d'un chargeur ne marchent pas avec un autre : le serveur et le client doivent donc avoir le même.
term-eula = L'EULA est l'accord de licence de Minecraft (Mojang) : les règles pour tous ceux qui lancent le jeu et un serveur. Tant qu'il n'est pas accepté, le serveur ne démarre pas.
term-address = L'adresse du serveur sur cet ordinateur. 127.0.0.1, c'est cet ordinateur lui-même, et le nombre après les deux-points est le port : c'est par lui que les joueurs entrent sur le serveur. Le port habituel de Minecraft est 25565.
term-properties = server.properties contient les propriétés du serveur : c'est son fichier de réglages principal. On y trouve le mode de jeu, la difficulté, le nombre de joueurs admis et le port. Le serveur crée ce fichier au premier lancement.
term-java = Java, c'est le programme sur lequel Minecraft tourne sur l'ordinateur. Les nouvelles versions du jeu demandent une Java récente ; le launcher Minecraft installe la bonne tout seul.
term-ram = La mémoire vive (RAM) est la mémoire de l'ordinateur où travaillent les programmes lancés. Quand elle manque, les programmes ralentissent ou se ferment.
term-game-memory = La mémoire du jeu, c'est la part de mémoire vive de l'ordinateur que le jeu a le droit de prendre. On la règle dans le launcher. Trop peu, et le jeu rame et plante ; trop, et tout l'ordinateur ralentit.
term-jvm-args = Les arguments JVM sont une ligne de réglages de Java dans l'installation du launcher Minecraft. Le nombre après -Xmx indique combien de mémoire le jeu peut prendre : -Xmx6G, c'est 6 Go.
term-port = Le port est le numéro d'une « porte » de l'ordinateur par laquelle le jeu se connecte au serveur. Il s'écrit dans l'adresse, après les deux-points. Le port habituel de Minecraft est 25565.
term-chunk = Un chunk est un morceau de monde de 16 × 16 blocs. Le jeu crée, enregistre et affiche le monde par chunks ; la distance d'affichage se compte aussi en chunks.
term-datapack = Un pack de données est un ensemble de données pour un monde : recettes, constructions, nouvelles règles. Il se trouve en général dans le dossier du monde et ne marche que là.
term-no-spawn = Un monstre n'apparaît pas là où il y a de la lumière de torches et d'autres blocs ; sur du verre, des feuilles, de la glace, une dalle du bas, un chemin de terre ou une terre labourée ; là où il y a moins de deux blocs de hauteur ; dans l'eau et sur des rails ; à moins de 24 blocs du point d'apparition du monde ; dans les biomes « Champs de champignons » et « Abîmes ». Les monstres n'apparaissent pas non plus à moins de 24 blocs d'un joueur. Une araignée a besoin d'un bloc de hauteur mais de plus de largeur, un enderman de trois blocs : la couche ne marque pas leurs places. Les slimes et les noyés ont leurs propres règles.
term-portal-search = Où le jeu cherche un portail : un carré autour du point dont il a besoin de l'autre côté, 16 blocs de chaque côté dans le Nether et 128 à la Surface, à toute hauteur. Le jeu prend le portail le plus proche dedans, et s'il n'y en a aucun, il en construit un nouveau à côté du point.
term-portal-one-way = Un portail à sens unique mène à un portail dont le retour ne ramène pas vers lui, mais vers un troisième. Le jeu ne retient pas les paires : à chaque passage, il cherche de nouveau le portail le plus proche de l'autre côté.
term-fresh = Une version toute récente a plus souvent des bugs : peu de gens l'ont déjà essayée. L'auteur les corrige en général vite, mieux vaut donc attendre un jour ou deux.
