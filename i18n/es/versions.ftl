versions-title = Versiones de “{ $name }”

versions-hint = Haz clic en una versión para ver qué trae de nuevo. Si la nueva da problemas, puedes volver a la anterior.
    .new = Haz clic en una versión para ver qué trae de nuevo. “Recomendada” es la que pone el botón “{ catalog-install }”.

versions-changes = Cambios en { $version }
versions-author = Según las notas del autor
versions-pending = Antes de sustituirlo, Modivi comprobará el archivo y los mods activos.
versions-choose = Elegir { $version }…
versions-loading = Mirando qué versiones hay…

versions-failed = No se pudo: { $error }

versions-none = Modrinth no tiene versiones para tu juego.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Algunos mods podrían no funcionar con la versión anterior aunque la comprobación no detecte problemas.
versions-unknown-file = No se pudo verificar “{ $name }” en Modrinth. Sin esta comprobación no se puede sustituir el mod.
versions-unchecked = No se pudo confirmar la compatibilidad. Revisa la conexión con Modrinth, la versión del juego, la variante del mod y el canal de actualizaciones. No se sustituyó el archivo.
versions-changed = El juego o sus archivos han cambiado. Compruébalos y vuelve a elegir la versión.
versions-requires = { $what ->
        [version] “{ $name }” necesita el mod “{ $mod }” justo en la versión { $version }.
        [other] “{ $name }” necesita una versión concreta del mod “{ $mod }”. No se pudo saber cuál.
        [mod] “{ $name }” necesita el mod “{ $mod }”, y no está entre los activados.
       *[nothing] “{ $name }” necesita otro mod de Modrinth. No se pudo saber cómo se llama.
    }

versions-newer = Más nuevas que la tuya · { $n }

versions-now = Instalada ahora

versions-older = Más antiguas

versions-beta = beta
    .tip = Versión de prueba: el autor todavía la está revisando y puede fallar.

versions-alpha = alfa
    .tip = Versión de prueba temprana: el autor apenas empezó a revisarla y puede fallar a menudo.

versions-row = { $version }{ $tag }, { $date }

versions-brings = Qué hay de nuevo si actualizas a { $version }

versions-takes = Qué se pierde si vuelves a { $version }

versions-own = Qué hay de nuevo en { $version }

versions-is-now = Esta es la versión instalada ahora

versions-update = Actualizar a { $version }

versions-back = Volver a { $version }…
    .tip = La que está instalada ahora irá a la copia de seguridad; puedes recuperarla en “{ history-title }”

versions-pin = Fijarla, para que “Actualizar todo” no la toque

versions-all = Para tu juego

versions-variants = { $n } { $n ->
        [one] variante
       *[other] variantes
    }

versions-advised = recomendada

versions-variant = Variante
    .pick = Esta versión viene en varios archivos. Elige cuál instalar: Modivi no sabe cuál necesitas.
    .switch = Instalar la variante “{ $variant }”

versions-install = Instalar esta versión

versions-hold = No actualizar automáticamente
    .tip = { care-pin-tip } { care-pin-update-tip }
