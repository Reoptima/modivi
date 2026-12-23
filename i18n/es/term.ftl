# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = El cliente es el juego Minecraft en el ordenador de un jugador, con el que entra en el servidor. Aquí es tu juego en Modivi.
term-client-pack = El modpack de cliente son los mods que instalan los jugadores para entrar en el servidor: todo lo que el servidor necesita y mods del lado del cliente para mayor comodidad. Aquí son los mods de tu juego.
term-client-mod = Un mod del lado del cliente solo funciona en el juego del jugador: interfaz, minimapa, shaders, mejoras de rendimiento. El servidor no lo necesita: algunos cargadores de mods lo omiten allí, y con otros puede impedir que el servidor se inicie.
term-server-mod = Un mod del lado del servidor solo funciona en el servidor: copias de seguridad, permisos de jugadores, protección de construcciones. Los jugadores no necesitan instalarlo.
term-side = El lado de un mod es el sitio donde funciona: en el cliente, en el servidor o en ambos. Lo indica el autor del mod en Modrinth o en el propio archivo del mod.
term-loader = El cargador de mods es el programa que ejecuta los mods: Fabric, Quilt, Forge o NeoForge. Los mods de un cargador no funcionan con otro, así que el servidor y el cliente deben tener el mismo.
term-eula = La EULA es el acuerdo de licencia de Minecraft (Mojang): las reglas para todos los que ejecutan el juego y un servidor. Mientras no se acepte, el servidor no se inicia.
term-address = La dirección del servidor en este ordenador. 127.0.0.1 es este mismo ordenador, y el número después de los dos puntos es el puerto: por él entran los jugadores al servidor. El puerto habitual de Minecraft es el 25565.
term-properties = server.properties contiene las propiedades del servidor: su archivo principal de ajustes. Ahí están el modo de juego, la dificultad, cuántos jugadores pueden entrar y el puerto. El servidor crea este archivo la primera vez que se inicia.
term-java = Java es el programa con el que funciona Minecraft en el ordenador. Las versiones nuevas del juego piden una Java nueva; el launcher de Minecraft instala la que hace falta él solo.
term-ram = La memoria RAM es la memoria del ordenador donde trabajan los programas abiertos. Cuando falta, los programas van lentos o se cierran.
term-game-memory = La memoria del juego es cuánta memoria RAM del ordenador puede usar el juego. Se ajusta en el launcher. Si es poca, el juego va lento y se cierra; si es demasiada, se ralentiza todo el ordenador.
term-jvm-args = Los argumentos de JVM son una línea de ajustes de Java en la instalación del launcher de Minecraft. El número después de -Xmx indica cuánta memoria puede usar el juego: -Xmx6G son 6 GB.
term-port = El puerto es el número de una “puerta” del ordenador por la que el juego se conecta al servidor. Se escribe en la dirección, después de los dos puntos. El puerto habitual de Minecraft es el 25565.
term-chunk = Un chunk es un trozo del mundo de 16 × 16 bloques. El juego crea, guarda y muestra el mundo por chunks; la distancia de renderizado también se cuenta en chunks.
term-datapack = Un paquete de datos es un conjunto de datos para un mundo: recetas, construcciones, reglas nuevas. Suele estar en la carpeta del mundo y solo funciona en él.
term-no-spawn = Un monstruo no aparece donde hay luz de antorchas y otros bloques; sobre cristal, hojas, hielo, una losa inferior, un camino de tierra o tierra de cultivo; donde hay menos de dos bloques de altura; en el agua y sobre raíles; a menos de 24 bloques del punto de aparición del mundo; en los biomas «Campo de champiñones» y «Oscuridad profunda». Además, los monstruos no aparecen a menos de 24 bloques de un jugador. A una araña le basta un bloque de altura, pero necesita más anchura, y a un enderman, tres bloques: la capa no marca sus sitios. Los slimes y los ahogados tienen sus propias reglas.
term-portal-search = Dónde busca el juego un portal: un cuadrado alrededor del punto que necesita del otro lado, 16 bloques hacia cada lado en el Nether y 128 en el Mundo superior, a cualquier altura. El juego toma el portal más cercano de ahí, y si no hay ninguno, construye uno nuevo junto al punto.
term-portal-one-way = Un portal de un solo sentido lleva a un portal cuyo camino de vuelta no lleva a él, sino a un tercero. El juego no recuerda parejas: cada vez que pasas, vuelve a buscar el portal más cercano del otro lado.
term-fresh = Una versión recién salida suele tener más errores: aún la ha probado poca gente. El autor suele corregirlos pronto, así que es mejor esperar uno o dos días.
