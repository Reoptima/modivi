# Texts of src/own_server/: «Servidor propio», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client, its mods the modpack de cliente; a mod is
# del lado del cliente, del lado del servidor or needed on both (Modrinth's «Lado del cliente», «Del lado del servidor»,
# «Cliente y servidor»).
# [words](term-…) marks words a tip explains: keep the mark round the same words of your language, with the
# same id. A line of a text may not start with "[".

# The page's name: «Ещё», Ctrl+K and the share button take it from here.
own_server-title = Servidor propio
own_server-about = Un servidor en una carpeta de este ordenador: Modivi compara sus mods con el modpack de cliente y ayuda a sincronizarlos.
own_server-empty = Enséñale a Modivi la carpeta de tu servidor
    .text = Busca [server.properties](term-properties), la carpeta mods y el archivo de inicio. Modivi guarda el análisis en la carpeta modivi. No iniciará el servidor.
own_server-add-first = Elegir la carpeta del servidor
own_server-add = Añadir un servidor
    .tip = Elegir otra carpeta de servidor
own_server-forget = Quitar de la lista
    .tip = El servidor solo desaparece de esta lista. Su carpeta y sus archivos se quedan como estaban.
# The title of the system's window for picking a folder.
own_server-pick = ¿Dónde está tu servidor?
own_server-reading = Leyendo la carpeta del servidor…
own_server-checking = Comprobando los mods del servidor…
# $folder: the folder's path.
own_server-gone = En la carpeta { $folder } ya no hay ningún servidor: la movieron o la borraron.

## What a picked folder is
own_server-is-game = Esta es la carpeta de un juego, no de un servidor
    .text = En { $folder } están los archivos del cliente. Para un servidor, elige la carpeta donde está [server.properties](term-properties).
own_server-as-game = Abrir como juego
own_server-not-server = Aquí no hay ningún servidor
    .text = En { $folder } no hay ni [server.properties](term-properties) ni los archivos que crea un servidor. Elige la carpeta desde la que se inicia el servidor.
own_server-both = Aquí hay un juego y un servidor
    .text = En { $folder } están los archivos de un cliente y de un servidor. ¿Abrir esta carpeta como servidor?
    .ok = Abrir como servidor

## The server's card
own_server-on = Iniciado
own_server-off = Detenido
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } sin mods
own_server-runs-unknown = { $engine } · no se pudo saber la versión del juego
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = El servidor no tiene [cargador de mods](term-loader): los mods se quedan en su carpeta y no funcionarán.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = El servidor responde en [{ $address }](term-address): { $online } de { $max } jugadores
    .note = Mientras el servidor está iniciado, Modivi no cambia sus archivos. Mirar y comparar sí se puede.
own_server-held = El servidor está iniciado: sus archivos están en uso
own_server-silent = En [{ $address }](term-address) no responde nadie: el servidor está detenido
own_server-eula-none = El servidor nunca se ha iniciado. La primera vez crea el archivo eula.txt y se para enseguida: así pide que aceptes la [EULA](term-eula).
own_server-eula-false = El servidor no se iniciará hasta que eula.txt diga eula=true: así se acepta la [EULA](term-eula). Lee el acuerdo y, si estás de acuerdo, cámbialo tú: Modivi no acepta por ti.
own_server-eula-read = Leer la EULA
own_server-eula-open = Abrir eula.txt
    .tip = El archivo se abre en un programa de texto: cambia ahí false por true y guarda
own_server-again = { common-check-again }
    .tip = Leer la carpeta del servidor de nuevo y preguntar si está iniciado
own_server-world = Abrir el mundo
    .tip = El mapa del mundo de este servidor, sus jugadores y sus progresos. Aquí el mundo solo se puede ver: Modivi no cambia nada en él.
own_server-folder = Abrir la carpeta
own_server-history = { history-title }
    .tip = Lo que Modivi cambió en este servidor. Cada cambio se puede deshacer.
# $n: how many problems.
own_server-problems = Problemas del servidor ({ $n })

## The server against the player's game, the client
own_server-verdict-in = El [modpack de cliente](term-client-pack) coincide con el servidor: los jugadores podrán entrar con él
# $n: how many mods.
own_server-verdict-maybe = Los mods son los mismos, pero { $n } { $n ->
        [one] mod está
       *[other] mods están
    } en otra versión: puede que el servidor no deje entrar a los jugadores
own_server-verdict-out = Con este [modpack de cliente](term-client-pack) no se puede entrar en el servidor
own_server-verdict-game = El servidor tiene otra versión del juego u otro [cargador de mods](term-loader)
own_server-count-not-on-server = En el servidor { $n ->
        [one] falta { $n } mod
       *[other] faltan { $n } mods
    } del modpack de cliente
own_server-count-not-mine = En el modpack de cliente { $n ->
        [one] falta { $n } mod
       *[other] faltan { $n } mods
    } del servidor
own_server-count-other = { $n } { $n ->
        [one] mod está
       *[other] mods están
    } en otra versión
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = El modpack de cliente son los mods de tu juego { $game }
own_server-asking-modrinth = Todavía le pregunto a Modrinth qué mods son [del lado del cliente](term-client-mod) y cuáles [del lado del servidor](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = El servidor tiene { $server } y el cliente { $mine }. Primero hace falta una misma versión del juego y un mismo [cargador de mods](term-loader): los mods de otra versión no funcionarán allí.
# $engine: the server's loader.
own_server-loader-where = Modivi no cambia el cargador del servidor. Se instala con el instalador para servidores de la web de { $engine }.
own_server-loader-none = El servidor no tiene [cargador de mods](term-loader). Se instala con un instalador para servidores, por ejemplo el de la web de Fabric. Modivi no lo toca.
own_server-to-server = Sincronizar con el cliente
    .tip = Poner en el servidor los mods del modpack de cliente que necesita, cambiar las otras versiones por las tuyas y quitar los mods del lado del cliente. Antes te enseño una lista con casillas.
    .ok = Sincronizar
    .note = Cambiaré cosas en la carpeta del servidor “{ $name }”. Todo lo reemplazado o quitado va a una copia: puedes deshacerlo en “{ history-title }” de este servidor.
own_server-to-game = Traer del servidor
    .tip = Poner en el cliente los mods del servidor que no tiene y sus versiones más nuevas. Antes te enseño una lista con casillas.
    .ok = Traer
    .note = Traeré los mods de la carpeta del servidor “{ $name }” y los pondré en tu juego. Puedes deshacerlo en “{ history-title }”.
own_server-share = Compartir el modpack de cliente
    .tip = Da a los jugadores el modpack de cliente como archivo, como imagen o por Wi-Fi. Si coincide con el servidor, podrán entrar con él.
own_server-nothing = No hay nada que cambiar: ya coincide todo
# A batch for a server that is running. $name: the server's folder.
own_server-running = El servidor “{ $name }” está iniciado
    .ok = { own_server-again }
    .note = Mientras el servidor está iniciado, los mods no se cambian: los tiene en uso y los nuevos solo funcionarían tras reiniciarlo. Detén el servidor y luego pulsa “{ own_server-again }”.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Cliente y servidor ({ $n })
    .text = Estos mods hacen falta en el [cliente](term-client) y en el servidor, y en las mismas versiones: si no, el servidor no deja entrar al jugador.
own_server-group-server = Mods del lado del servidor ({ $n })
    .text = Los [mods del lado del servidor](term-server-mod) solo funcionan en el servidor: en el cliente no están, y es lo normal.
own_server-group-game = Mods del lado del cliente ({ $n })
    .text = Los [mods del lado del cliente](term-client-mod) solo funcionan en el juego: el servidor no los necesita.
own_server-group-unknown = Lado sin indicar ({ $n })
    .text = Modrinth no conoce estos mods, y los propios mods no indican su [lado](term-side). Decide tú.
own_server-group-notes = Solo para que lo sepas ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: en el cliente { $mine }, en el servidor { $theirs }
own_server-row-not-on-server = { $name } — no está en el servidor
own_server-row-not-mine = { $name } — no está en el cliente
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Iguales ({ $n }): { $names }
own_server-row-extra = { $name } — [mod del lado del cliente](term-client-mod) en el servidor: puede impedir que se inicie
own_server-row-skipped = { $name } — [mod del lado del cliente](term-client-mod) en el servidor: el servidor no lo carga, puedes quitarlo
own_server-row-unsure-mine = { $name } — está en el cliente, en el servidor no
own_server-row-unsure-theirs = { $name } — está en el servidor, en el cliente no

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Poner en el servidor
own_server-group-swap = El servidor tiene otra versión: poner la del cliente
own_server-group-extra = Mods del lado del cliente: quitar del servidor
own_server-group-out = Solo están en el servidor, pero el cliente también los necesita: quitar del servidor
own_server-group-unsure = Lado sin indicar: poner en el servidor
own_server-group-take = Poner en el cliente
own_server-group-newer = Más nuevos en el servidor
own_server-group-unsure-game = Lado sin indicar: poner en el cliente
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: de { $from } a { $to }{ $newer ->
        [theirs] {" "}(más nueva en el servidor)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: de { $from } a { $to }
own_server-line-out = { $name }
# Under the window's list of what stays as it is.
own_server-kept = { $name } — mod del lado del servidor, se queda

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Plugins ({ $n })
own_server-plugins-none = La carpeta plugins todavía está vacía.
own_server-plugins-update-all = Actualizar todos ({ $n })
    .tip = Versiones nuevas de Modrinth para este servidor. Primero te enseño qué hay de nuevo en ellas.
# The tip of a plugin's switch.
own_server-plugin-is-on = El plugin está activado. Uno desactivado se queda en la carpeta, el servidor simplemente no lo carga.
own_server-plugin-is-off = El plugin está desactivado. Actívalo y el servidor lo cargará en el próximo arranque.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = solo para Paper
own_server-plugin-not-on-modrinth = no está en Modrinth
own_server-plugin-settings = Ajustes
# $version: the new version.
own_server-plugin-update = Actualizar a { $version }
own_server-settings = Ajustes del servidor
    .tip = Las propiedades del servidor (server.properties) y otros archivos de ajustes del servidor, en la misma ventana que los ajustes de los mods
    .mods = Las propiedades del servidor (server.properties) y los ajustes de sus mods de la carpeta config, en la misma ventana que los ajustes de los mods del juego
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = no es un plugin
own_server-plugin-is-mod = es un mod, no un plugin: Paper y Spigot no ejecutan mods
own_server-plugin-broken = no se puede leer su plugin.yml
# $file: the file; $why: one of the three above.
own_server-plugin-bad = En la carpeta plugins hay “{ $file }”: { $why }. Seguramente sobra ahí.
own_server-plugin-twice = El plugin “{ $name }” está dos veces. El servidor solo cargará uno; mejor quita el viejo.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = El plugin “{ $name }” necesita el plugin “{ $dep }”, y no está. Sin él, “{ $name }” no arrancará.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = “{ $name }” está hecho para Minecraft { $api } y posteriores, pero el servidor es { $mc }. El servidor no lo cargará.
own_server-plugin-paper-only = “{ $name }” solo funciona en Paper, y este servidor es Spigot.
