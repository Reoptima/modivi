# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = The client is the Minecraft game on a player's computer, the one they join the server with. Here it's your game in Modivi.
term-client-pack = The client modpack is the set of mods players install to join the server: everything the server needs, plus client-side mods for comfort. Here, these are the mods of your game.
term-client-mod = A client-side mod works only in a player's game: the interface, a minimap, shaders, speed-ups. The server doesn't need it: some mod loaders skip it there, with others it may keep the server from starting.
term-server-mod = A server-side mod works only on the server: backups, player permissions, protection of builds. Players don't need to install it.
term-side = A mod's side is where it works: in the client, on the server, or in both. The mod's author sets it on Modrinth or in the mod's own file.
term-loader = A mod loader is the program that runs mods: Fabric, Quilt, Forge or NeoForge. Mods for one loader don't work in another, so the server and the client must have the same one.
term-eula = The EULA is Mojang's license agreement for Minecraft: the rules for everyone who runs the game and a server. Until it's accepted, the server won't start.
term-address = The server's address on this computer. 127.0.0.1 is this computer itself, and the number after the colon is the port players join the server through. Minecraft's usual port is 25565.
term-properties = server.properties holds the server's properties: its main settings file. It has the game mode, the difficulty, how many players may join and the port. The server makes this file on its first start.
term-java = Java is the program Minecraft runs on in the computer. New game versions ask for a newer Java; the Minecraft Launcher installs the right one itself.
term-ram = RAM (memory) is the computer's memory where running programs work. When there isn't enough, programs slow down or close.
term-game-memory = The game's memory is how much of the computer's RAM the game may use. You set it in the launcher. Too little, and the game lags and crashes; too much, and the whole computer slows down.
term-jvm-args = JVM Arguments is a line of Java settings in an installation of the Minecraft Launcher. The number after -Xmx there is how much memory the game may use: -Xmx6G is 6 GB.
term-port = A port is the number of a “door” on a computer that the game connects to a server through. It's written after the colon in the address. Minecraft's usual port is 25565.
term-chunk = A chunk is a piece of the world, 16 × 16 blocks. The game makes, stores and shows the world in chunks; render distance is counted in chunks too.
term-datapack = A data pack is a set of data for a world: recipes, structures, new rules. It usually sits in the world's folder and works only in that world.
term-no-spawn = A monster will not spawn where there is light from torches and other blocks; on glass, leaves, ice, a bottom slab, a dirt path or farmland; where there is less than two blocks of height; in water and on rails; within 24 blocks of the world spawn; in the “Mushroom Fields” and “Deep Dark” biomes. Monsters also do not spawn within 24 blocks of a player. A spider needs one block of height but more width, an enderman three blocks: the layer does not mark their places. Slimes and drowned have their own rules.
term-portal-search = Where the game looks for a portal: a square around the point it needs on the other side, 16 blocks each way in the Nether and 128 in the Overworld, at any height. The game takes the nearest portal in it, and if there is none, builds a new one next to the point.
term-portal-one-way = A one-way portal leads to a portal whose way back goes not to it but to a third one. The game does not remember pairs: each time you go through, it looks for the nearest portal on the other side again.
term-fresh = A brand-new version has bugs more often: few people have tried it yet. The author usually fixes them quickly, so it is better to wait a day or two.
