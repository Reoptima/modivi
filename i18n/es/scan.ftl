scan-profile-plain = { $mc } — sin mods
scan-profile = { $mc } — { $loader } { $version }
scan-loader-none = juego sin mods

scan-file-not-pack = no es un paquete
scan-file-broken = el archivo está dañado
# Temporary read failure during a scan, also shown when sharing.
scan-unread = No se pudo leer { $file }. Vuelve a comprobarlo en un momento.
scan-unread-short = Aún no se pudo leer el archivo
scan-file-not-resourcepack = no es un paquete de recursos (quizá es un archivo comprimido con paquetes dentro)
scan-file-not-shader = no es un shader
scan-file-not-datapack = no es un paquete de datos
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = es un plugin para servidores Paper y Spigot, no un mod

scan-folder-mods = mods
scan-folder-packs = paquetes de recursos
scan-folder-shaders = shaders
scan-folder-datapacks = paquetes de datos
scan-folder-plugins = plugins
scan-folder-world = paquetes de datos del mundo “{ $world }”

scan-fix-remove = Quitar
scan-fix-remove-old = Quitar la vieja
scan-fix-remove-name = Quitar “{ $name }”
scan-fix-update = Actualizar “{ $name }”
scan-fix-loader = Actualizar { $loader } a { $version }
scan-fix-download = Descargar “{ $name }”
scan-fix-replace = Cambiar por { $version }
scan-library-off = Tus mods necesitan “{ $name }”. Está desactivado.
scan-library-choice = No se pudo elegir un mod para “{ $mod }”. Revisa los mods desactivados en la lista.
scan-enable-changed = No se pudo activar el mod. Vuelve a comprobar el juego y los archivos.
scan-fix-enable = Activar “{ $name }”
scan-fix-off = Desactivar “{ $name }”
scan-fix-keep-on = Dejarlo activado
scan-fix-config-back = Dejar como estaba
scan-fix-config-reset = Reiniciar ajustes

scan-loader-new = Salió una versión nueva de { $loader }: { $version } (tienes { $have }). No es obligatorio actualizar, pero algunos mods nuevos la piden.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Salió una versión nueva de { $loader }: { $version } (tienes { $have }). Parece que esta versión del juego se configuró a mano. Modivi no la cambia para que no se pierda lo que se le añadió: el instalador del sitio pone una nueva al lado, sin esos añadidos. No es obligatorio actualizar, pero algunos mods nuevos la piden.
scan-loader-new-other = Salió una versión nueva de { $loader }: { $version } (tienes { $have }). La instala { $launcher }: puedes actualizarla en los ajustes de la instancia. No es obligatorio actualizar, pero algunos mods nuevos la piden.
scan-loader-new-server = Salió una versión nueva de { $loader }: { $version } (el servidor tiene { $have }). Puedes actualizarla con el mismo instalador con el que se montó el servidor. No es obligatorio actualizar, pero algunos mods nuevos la piden.
scan-stray = En la carpeta “{ $folder }” hay “{ $file }”, pero el juego no ve archivos así. Seguramente sobra.
scan-nested = En la carpeta “{ $folder }”, dentro de “{ $mods }”, { $n ->
        [one] hay { $n } mod
       *[other] hay { $n } mods
    }: el juego no carga mods de carpetas dentro de “{ $mods }”.
scan-config-broken = Los ajustes de “{ $name }” están rotos (archivo “{ $file }”, línea { $line }). Por eso el juego puede no arrancar.
scan-config-broken-file = El archivo de ajustes “{ $file }” está roto (línea { $line }). Por eso el juego puede no arrancar.
scan-twice = “{ $name }” está instalado dos veces. El juego usará solo una copia: es mejor quitar la vieja.
scan-not-a-mod = “{ $file }” no parece un mod: el juego no lo cargará.
scan-not-a-mod-why = “{ $file }” no parece un mod: el juego no lo cargará ({ $why }).
scan-wrong-loader = “{ $name }” está hecho para { $wants }. No funcionará con { $have } en la versión elegida.
# Multiple loaders and no reliable last launch.
scan-choose-game = Elige una versión del juego arriba para comprobar tus mods. Modivi no pudo saber cuál usaste por última vez.
scan-server-only = “{ $name }” solo sirve para servidores: en el juego normal no hace nada.
scan-client-only = “{ $name }” es un mod del lado del cliente: en un servidor sobra y puede impedir que el servidor arranque.
scan-client-skipped = “{ $name }” es un mod del lado del cliente: el servidor no lo carga. No molesta, pero aquí sobra; puedes quitarlo.
scan-dep-missing = “{ $name }” necesita otro mod, “{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}(versiones { $rule })
    }, y no lo tienes.{ $search ->
        [failed] {" "}No se pudo encontrar en Modrinth: búscalo por el nombre.
        [unfit] {" "}En Modrinth no hay una versión para tu juego.
       *[other] {""}
    }
scan-wrong-game = “{ $name }” está hecho para otra versión del juego (necesita { $rule } y tú tienes { $have }).
scan-dep-version = “{ $name }” necesita otra versión de “{ $dep }”: necesita { $rule } y tienes { $have }.{ $installer ->
        [yes] {" "}Actualiza { $dep } con su instalador.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = “{ $name }” solo funciona con otra versión de “{ $mod }”: necesita { $rule }, y a los demás mods les sirve { $other }. Junto con ellos no arrancará.
scan-dep-optional = “{ $name }” no funciona con cualquier versión de “{ $dep }”: admite { $rule } y tienes { $have }. Con los dos juntos, el juego no se iniciará.
scan-rule-or = {" "}o{" "}
scan-breaks = “{ $name }” y “{ $other }” no funcionan juntos, según su autor. Deja solo uno.
scan-conflicts = “{ $name }” y “{ $other }” pueden llevarse mal, según su autor.
scan-incompatible = “{ $name }” y “{ $other }” no funcionan juntos (así lo indica Modrinth). Deja solo uno.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] «{ $name }» { $version } usa partes de «{ $other }» que la versión { $new } no tiene.
   *[0] «{ $name }» { $version } usa partes de «{ $other }» que la versión { $new } no tiene, y puede que no funcione bien.
}
scan-unused-library = “{ $name }” es una biblioteca para otros mods, pero ahora ninguno la necesita. Puedes quitarla.
scan-bad-file = En la carpeta “{ $folder }” hay “{ $file }”: { $problem }.
scan-datapack-format = El paquete de datos “{ $name }” del mundo “{ $world }” está hecho para otra versión del juego y puede que no funcione (formato { $lo }–{ $hi }, se necesita { $want }).
scan-pack-format = { $state ->
        [on] Para el juego, el paquete de recursos “{ $name }” es de otra versión, así que lo desactivará al iniciarse. Puedes dejarlo activado, pero algunas imágenes pueden verse mal
       *[off] El paquete de recursos “{ $name }” está hecho para otra versión del juego y algunas imágenes pueden verse mal
    }{ $told ->
        [no] {""}
       *[yes] {" "}(formato { $lo }–{ $hi }, se necesita { $want })
    }.
scan-pack-missing = El paquete de recursos “{ $name }” está activado en el juego, pero falta su archivo. Al iniciarse, el propio juego lo quitará de la lista.
scan-project-gone = El mod “{ $name }” desapareció entero de Modrinth, aunque antes estaba. Pasa cuando encuentran un virus en un mod, o cuando el autor simplemente lo borra. Es mejor quitarlo hasta saber qué pasó.
scan-version-gone = Quitaron de Modrinth tu versión del mod “{ $name }”. Normalmente se quitan así las versiones viejas, pero a veces las que tienen virus. Es mejor instalar otra.
scan-unknown-origin = No sé de dónde es el mod “{ $name }”: en Modrinth no hay un archivo así. ¿Lo descargaste tú, de CurseForge, GitHub o la web del autor? Entonces todo está bien. Si no te acuerdas de dónde, mejor quítalo.
scan-world-lacking = Se jugó con el mod “{ $name }” en { $place }, y { $state ->
        [off] ahora está desactivado
       *[missing] ahora no está
    }. Si entras ahí sin él, todo lo que viene de él se perderá para siempre.
scan-overlap = “{ $pack }” reemplaza { $n } { $n ->
        [one] imagen
       *[other] imágenes
    } de “{ $other }”. Es normal: así funcionan los paquetes.

scan-keep-fits = esta versión también sirve para la nueva
scan-keep-likely = seguramente funcionará así
scan-keep-unknown = no está en Modrinth: míralo en la web del autor
