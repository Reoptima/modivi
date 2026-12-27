share-pack-file = Modpack { $mc } { $time }
share-pack-name = Modpack { $mc }
share-pack-summary = Hecho con Modivi

share-server-folder = Mods para el servidor { $mc } { $time }
share-server-readme = LÉEME
share-server-title = Mods para un servidor de Minecraft { $mc }
share-server-put = Pon todos los .jar de esta carpeta en la carpeta mods del servidor.
share-server-loader = El servidor necesita { $loader } { $version } para Minecraft { $mc }.
share-server-no-loader = El servidor necesita Minecraft { $mc }.
share-server-taken = Incluidos: { $n }.
share-server-left = No incluidos: solo se necesitan en el propio juego y el servidor no los necesita ({ $n }):
share-server-unsure = Incluidos por si acaso: en Modrinth no hay datos sobre ellos ({ $n }):

share-list-title = Mis mods para Minecraft { $game }
share-list-mods = Mods ({ $n }):
share-list-packs = Paquetes de recursos ({ $n }):
share-list-shaders = Shaders ({ $n }):

share-no-index = el archivo no tiene lista de mods: no es un modpack de Modrinth (.mrpack)
share-no-name = sin nombre
share-other-game = El modpack está hecho para Minecraft { $theirs } y tú tienes elegida la versión { $mine }.
share-other-loader = Los mods del modpack son para { $theirs } y tú tienes { $mine }.
share-offline = Sin conexión con Modrinth: ahora no hay con qué comparar los archivos, y no pude saber las versiones de los mods del modpack. Donde no esté claro qué es más nuevo, decide tú.
share-lan-offline = Sin conexión a Modrinth. Ahora no puedo comprobar los archivos del otro ordenador. Revisa la selección.
share-strange = Un mod es un programa. Los mods sin marca no son de Modrinth: Modrinth no conoce estos archivos y no hay con qué compararlos. Márcalos si confías en quien te los pasó.
share-strange-offline = Un mod es un programa. Ahora no hay con qué comparar los mods sin marca: no hay conexión con Modrinth. Márcalos si confías en quien te los pasó.
share-have = Ya los tienes, exactamente iguales: { $n }.
share-foreign = Me saltaré los archivos que no son de Modrinth: { $n }.
share-other-files = Los ajustes y demás archivos del modpack ({ $n }) no los toco: solo mods, paquetes de recursos y shaders.
share-kept-newer = { $name }: tienes { $ours }, más nueva que la del modpack ({ $theirs })
share-update-line = { $name }: de { $ours } a { $theirs }
share-unsure-line = { $name }: tienes { $ours }, en el modpack { $theirs }
share-ver-unsure = tienes { $ours }, el modpack trae { $theirs }
share-group-get = No los tienes: descargar
share-group-take = No los tienes: tomar del archivo del modpack
share-group-newer = Más nuevo en el modpack: actualizar
share-group-unsure = No sé cuál es más nuevo: ¿cambiar por la versión del modpack?
share-group-friend = No los tienes: tomar por Wi-Fi
share-group-friend-unknown = No los tienes: tomar por Wi-Fi (Modrinth no conoce estos archivos)
share-group-strange = Mods que no son de Modrinth: instalar si confías en quien los envía
share-picture-none = en esta imagen no hay ningún modpack de Modivi
share-picture-newer = esta imagen la hizo una versión más nueva de Modivi; actualiza el programa
share-picture-gone = Me saltaré los archivos que ya no están en Modrinth: { $n }.

share-group-world = El mundo: a “Un jugador”

share-world-line = “{ $world }” ({ $size })

share-world-line-renamed = “{ $world }” ({ $size }). Ya tienes un mundo con ese nombre, así que este se llamará “{ $name }”.

share-world-programs = Me saltaré { $n ->
    [one] { $n } programa
   *[other] { $n } programas
} del mundo “{ $world }”: el mundo no los necesita.

share-group-settings = Ajustes del modpack
share-settings-line = Ajustes de mods y del juego del modpack: { $n } { $n ->
    [one] archivo
   *[other] archivos
}
share-settings-put = Los ajustes del modpack están en su sitio: { $n } { $n ->
    [one] archivo
   *[other] archivos
}
