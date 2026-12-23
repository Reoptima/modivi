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
updating-stuck = Ahora no se pueden actualizar
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [salieron hace menos de un día](term-fresh), por eso no están marcadas
    .ticked = [salieron hace menos de un día](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } sin marcar: { $n ->
        [one] [salió hace menos de un día](term-fresh)
       *[other] [salieron hace menos de un día](term-fresh)
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Salió { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } a { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = junto con: { $names }
updating-refuses = no funciona con “{ $name }” { $version }
updating-refused = “{ $name }” { $version } no funciona con esta versión
updating-needs = necesita la versión nueva de “{ $name }”
updating-unread = Sin comprobar: no se pudo leer la versión nueva
# The title when not one can be updated.
updating-none = Por ahora no se puede actualizar
updating-checking = Comprobando qué se puede actualizar junto…
# $error: what went wrong.
updating-failed = No se pudo comprobar qué se puede actualizar: { $error }
updating-fine = Comprobado: según lo que dicen los propios mods, tras la actualización no se rompe nada.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Si actualizas todo lo marcado, el juego no arrancará: lo dicen los propios mods.
# $errors: what went wrong, several joined.
updating-not-read = No se pudieron leer todas las versiones nuevas: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = También hacen falta: { $names }. Sin { $n ->
        [1] este mod
       *[other] estos mods
    } no se puede actualizar lo que elegiste, por eso ya { $n ->
        [1] está marcado
       *[other] están marcados
    }.
updating-said-on = También se marcó: { $names }. “{ $name }” solo se puede actualizar junto con { $n ->
        [1] este mod
       *[other] estos mods
    }.
updating-said-off = También se desmarcó: { $names }. Sin la versión nueva de “{ $name }” no se { $n ->
        [1] puede actualizar este mod
       *[other] pueden actualizar estos mods
    }.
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
updating-blocker-needed = Otros mods necesitan este, así que no se puede desactivar
updating-blocker-both = Este mod no es el único que frena estas actualizaciones
# The button beside it.
updating-off = Desactivar y actualizar { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = se desactivará
updating-keep = No desactivar
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Ahora no se pueden actualizar: { $n }
# On the right until a mod is picked.
updating-pick = Haz clic en un mod de la izquierda: aquí verás sus novedades.
# At the bottom, beside the buttons.
updating-back = Puedes deshacerlo todo en “{ history-title }”
