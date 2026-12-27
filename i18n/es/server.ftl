server-title = Comprobar un servidor

server-about = Pregunto a los servidores de tu lista del juego (“Multijugador”) y al que escribas por su dirección, igual que les pregunta el propio juego. Y solo mientras esta ventana está abierta.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Dirección del servidor
    .hint = Dirección del servidor: play.example.org o 192.168.1.5
    .check = Comprobar

server-empty = Todavía no hay servidores en el juego.

server-empty-how = Escribe una dirección arriba o añade el servidor en el propio juego: pulsa “Multijugador” y luego “Añadir servidor”. Después pulsa aquí “{ common-check-again }”.

server-asking = Preguntando al servidor…

server-again = { common-check-again }
    .tip = Preguntar otra vez a todos los servidores. También vuelvo a leer la lista de servidores.

server-verdict-in = Te dejará entrar

server-verdict-version = La versión encaja

server-verdict-maybe = Puede que no te deje

server-verdict-out = No te dejará entrar

server-verdict-gone = No responde

server-no-name = Esa dirección no existe. Comprueba que esté bien escrita en el juego.

server-closed = El servidor no responde: está apagado, o tiene otra dirección u otro [puerto](term-port).

server-silent = En esa dirección hay algo, pero no responde como un servidor de Minecraft.

server-same-game = La misma versión del juego: { $version }.
    .named = La misma versión del juego: { $version } ({ $server }).

server-other-game = El servidor tiene la versión { $theirs } y tú tienes la { $mine }. El juego dirá “¡Versión incompatible!”: necesitas la misma versión que el servidor.
    .unnamed = El servidor tiene otra versión del juego y tú tienes la { $mine }. El juego dirá “¡Versión incompatible!”: necesitas la misma versión que el servidor.

server-players = Jugando: { $online } de { $max }.
    .only = Jugando: { $online }.
    .hidden = El servidor no dice cuántos están jugando.

server-players-names = Jugando: { $online } de { $max } — { $names }.
    .only = Jugando: { $online } — { $names }.

server-full = El servidor está lleno: te dejará entrar cuando alguien salga.

server-other-loader = El servidor tiene mods para { $theirs } y tú tienes { $mine }: con esos mods no se puede entrar.

server-mods-none = El servidor no tiene mods que también necesite el juego.

server-mods-same = Tienes todos los mods del servidor, en las mismas versiones ({ $n }).

server-mods-missing = Te faltan mods que tiene el servidor ({ $n }): { $names }.

server-get = Instalar lo que falta ({ $n })
    .tip = Buscaré estos mods en Modrinth, en la misma versión que en el servidor, y te preguntaré qué instalar.

server-get-looking = Buscando en Modrinth…
server-refused = La última vez el servidor no te dejó entrar: { $n ->
        [one] faltaba { $n } mod
       *[other] faltaban { $n } mods
    }
server-refused-get = Instalar
    .tip = Buscar estos mods en Modrinth para tu juego y preguntar qué instalar

server-mod-other = { $name }: en el servidor { $theirs }, tú tienes { $ours }.

server-mod-versions = Otras versiones
    .tip = Todas las versiones de este mod: puedes instalar la que tiene el servidor.

server-mods-cut = El servidor no envió la lista completa de mods: es demasiado larga. He comprobado lo que llegó.

server-neoforge = El servidor usa NeoForge: no dice de antemano qué mods tiene. Solo he comprobado la versión del juego. La lista de mods suele estar en la web del servidor, o la tiene su dueño.

server-no-mods = El servidor no dice qué mods tiene: es lo habitual en los servidores normales y en los de Fabric. Solo he comprobado la versión del juego. La lista de mods suele estar en la web del servidor, o la tiene su dueño.

server-ms = Respuesta: { $ms } ms

server-get-title = ¿Instalar mods para el servidor “{ $server }”?
    .ok = Instalar

server-get-note = Tomo los mods solo de Modrinth y compruebo cada archivo.

server-group-same = No los tienes: descargar de Modrinth la misma versión que en el servidor

server-group-near = Modrinth no tiene esa versión: ¿instalar otra? Con ella puede que el servidor no te deje entrar.
server-group-newest = Faltaban para el servidor: la versión más nueva para tu juego

server-get-line = { $name } { $version }

server-near-line = { $name }: en el servidor { $theirs }, en Modrinth hay { $ours }

server-get-not-found = No encontrado en Modrinth para tu juego ({ $n }): { $names }. Pregunta al dueño del servidor dónde conseguirlos: muchos servidores tienen su propio archivo de modpack. Si ahora no tienes internet, prueba más tarde.

server-get-none = No encontré estos mods en Modrinth para tu juego. Pide al dueño del servidor el archivo de su modpack.
