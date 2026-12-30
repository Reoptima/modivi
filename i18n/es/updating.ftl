## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Se pueden actualizar
# While it is not checked which of them go in.
updating-list = Actualizaciones
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Hacen falta junto con él
       *[other] Hacen falta junto con ellos
    }
updating-held = No se pueden actualizar por un conflicto
updating-stuck = { $what ->
        [new] Ahora no se puede instalar
       *[old] Ahora no se pueden actualizar
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Salió { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } a { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = junto con: { $names }
updating-refuses = no funciona con “{ $name }” { $version }
updating-refused = “{ $name }” { $version } no funciona con esta versión
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] «{ $name }» { $version } usa partes de este mod que esta versión no tiene
       *[0] «{ $name }» { $version } usa partes de este mod que esta versión no tiene, y puede que no funcione bien
    }
updating-needs = { $what ->
        [new] necesita “{ $name }”, que ahora no se puede instalar
       *[old] necesita la versión nueva de “{ $name }”
    }
# Under a new mod that is here already.
updating-twice = ya está instalado: “{ $name }” { $version }
updating-unread = Sin comprobar: no se pudo leer el archivo
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Comprobado solo en parte: no se pudo leer de antemano una parte del archivo
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Comprobado solo en parte: necesita “{ $name }”, que no se leyó por completo
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] paquete de recursos
        [shader] shader
       *[datapack] paquete de datos
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = mod nuevo, hace falta para: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Instalar { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Este mod aún no lo tienes. Su descripción no se cargó.
# Over it: a mod that is not here yet.
updating-about = Qué es este mod: { $name }
# The title when not one can be updated.
updating-none = Por ahora no se puede actualizar
updating-checking = { $what ->
        [new] Comprobando si funciona con tus otros mods…
       *[old] Comprobando qué se puede actualizar junto…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] No se pudo comprobar si funciona con tus otros mods: { $error }
       *[old] No se pudo comprobar qué se puede actualizar: { $error }
    }
updating-fine = { $what ->
        [new] Comprobado: según lo que dicen los propios mods, no se rompe nada.
       *[old] Comprobado: según lo que dicen los propios mods, tras la actualización no se rompe nada.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] Si instalas todo lo marcado, el juego no arrancará: lo dicen los propios mods.
       *[old] Si actualizas todo lo marcado, el juego no arrancará: lo dicen los propios mods.
    }
# $errors: what went wrong, several joined.
updating-not-read = No se pudieron leer todos los archivos: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Cuando se descarguen los archivos, los comprobaré enteros. Si encuentro un problema, no cambiaré nada y te lo diré.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = { $n ->
        [1] También hace falta
       *[other] También hacen falta
    }: { $names }. Sin { $n ->
        [1] este mod
       *[other] estos mods
    } no se puede actualizar lo que elegiste, por eso ya { $n ->
        [1] está marcado
       *[other] están marcados
    }.
updating-said-on = { $what ->
        [new] También se marcó: { $names }. “{ $name }” solo se puede instalar junto con { $n ->
                [1] este mod
               *[other] estos mods
            }.
       *[old] También se marcó: { $names }. “{ $name }” solo se puede actualizar junto con { $n ->
                [1] este mod
               *[other] estos mods
            }.
    }
updating-said-off = También se desmarcó: { $names }. Sin la versión nueva de “{ $name }” no se { $n ->
        [1] puede actualizar este mod
       *[other] pueden actualizar estos mods
    }.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = También se marcó: { $names }. “{ $name }” solo hace falta junto con eso.
updating-said-without = { $what ->
        [new] Sin marcar “{ $name }” no se puede instalar: { $names }. También se desmarcó.
       *[old] Sin “{ $name }” no se puede actualizar: { $names }. También se desmarcó.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = También se desmarcó: { $names }. Sin lo demás no hace falta.
# The card on the right. $n: how many updates.
updating-card = Ahora no se pueden actualizar por un conflicto: { $n }
    .text = Las versiones nuevas de estos mods no funcionan con lo que tienes instalado. Si actualizas aunque sea uno, el juego no arrancará. Cuando salgan versiones sin conflicto, te volveré a ofrecer la actualización.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Conflicto con este mod:
       *[other] Conflicto con estos mods:
    }
# Under such a mod. $n: how many updates.
updating-holds = impide actualizar: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Tiene una versión alfa, { $version }, que según su descripción encaja.
       *[beta] Tiene una versión beta, { $version }, que según su descripción encaja.
    } Ofrezco esas versiones si las eliges en «{ setup-title }» → «{ setup-channel-title }».
updating-blocker-needed = Otros mods necesitan este, así que no se puede desactivar
updating-blocker-both = { $what ->
        [new] Este mod no es el único que lo impide
       *[old] Este mod no es el único que frena estas actualizaciones
    }
# The button beside it.
updating-off = Desactivar y actualizar { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = se desactivará
updating-keep = No desactivar
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Ahora no se pueden actualizar: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Haz clic en un mod de la izquierda: aquí verás qué es o qué novedades trae.
       *[old] Haz clic en un nombre de la izquierda: aquí verás las novedades.
    }
# At the bottom, beside the buttons.
updating-back = Puedes deshacerlo todo en “{ history-title }”
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Mods nuevos
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = { $n ->
        [1] Se actualizan junto con él
       *[other] Se actualizan junto con ellos
    }
# Under one of them, small. $names: the mods that need it.
updating-wanted = la versión nueva hace falta para: { $names }
