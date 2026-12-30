history-title = Lo que cambió Modivi
history-hint = Cada cambio se puede deshacer: los archivos viejos esperan en copias.
history-reading = Leyendo lo que cambió…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Aquí todavía no hay cambios que se puedan deshacer.

history-total = Las copias ocupan { $size }

history-free = Liberar espacio…
    .tip = Se abre “Espacio en disco”: allí puedes borrar de una vez todas las copias de hace más de un mes
history-folder = Abrir la carpeta de copias


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = comparte archivos con el registro del { $when }: ocupan espacio una sola vez

history-what-exactly = Qué exactamente: { $n } { $n ->
        [one] archivo
       *[other] archivos
    }
history-old = registro antiguo: volverán los archivos quitados, pero las versiones nuevas se quedan; lo que sobre te lo dirá luego la página “Mi juego”
history-ai = Lo hizo la IA
history-undo = Dejar como estaba

history-delete-tip = Borrar la copia para siempre. Después este cambio ya no se podrá deshacer.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Borrar la copia para siempre: { $what }


history-step-on = activado { $file }
history-step-off = desactivado { $file }
history-step-replaced = reemplazado { $file }

history-step-swapped = { $old }, en su lugar { $new }
history-step-removed = quitado { $file }
history-step-added = añadido { $file }



history-files = { $act ->
        [updated] Actualizado
        [added] Instalado
        [removed] Quitado
        [off] Desactivado
        [on] Activado
       *[changed] Cambiado
    }: { $what }

history-trim = Recorte del mundo “{ $world }”

history-settings = Ajustes de mods cambiados: { $n } { $n ->
        [one] archivo
       *[other] archivos
    }
history-options = Opciones del juego cambiadas
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Cambiado: { $what }
history-launcher = Instalación del juego en el launcher cambiada

history-world = { $act ->
        [added] Mundo “{ $name }” añadido
        [removed] Mundo “{ $name }” quitado
       *[changed] Mundo “{ $name }” recuperado desde una copia
    }

history-mixed = { $n } { $n ->
        [one] archivo cambiado
       *[other] archivos cambiados
    }: { $parts }

history-undone = De nuevo como estaba: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] paquete de recursos
           *[other] paquetes de recursos
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] paquete de datos
           *[other] paquetes de datos
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [one] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [one] paquete de recursos
           *[other] paquetes de recursos
        }
        [shader] { $n } { $n ->
            [one] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [one] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [one] paquete de datos
           *[other] paquetes de datos
        }
    } — { $names }

history-what-file = { $kind ->
        [mod] mod
        [pack] paquete de recursos
        [shader] shader
        [plugin] plugin
       *[datapack] paquete de datos
    } “{ $name }”

history-what-settings = ajustes de mods: { $n } { $n ->
        [one] archivo
       *[other] archivos
    }
history-what-options = opciones del juego
history-what-launcher = instalación del juego en el launcher

history-what-world = mundo “{ $name }”

history-what-mixed = { $n } { $n ->
        [one] archivo
       *[other] archivos
    }: { $parts }

history-part-mods = mods
history-part-packs = paquetes de recursos
history-part-shaders = shaders
history-part-datapacks = paquetes de datos
history-part-plugins = plugins
history-part-worlds = mundos
history-part-settings = ajustes de mods
history-part-options = opciones del juego
history-part-launcher = launcher
history-part-other = otros archivos



history-undo-what = { $what } — { $ago }
history-undo-note = Los archivos que aparecieron después de este cambio no se borrarán: también irán a una copia, y eso se podrá deshacer.



history-delete-ask = ¿Borrar la copia para siempre ({ $size })?
    .text = Los mods, mundos y ajustes en sí no cambiarán. Pero este cambio ya no se podrá deshacer.
history-delete-shared = ¿Borrar la copia para siempre (se liberan { $size })?
    .text = Parte de sus archivos también está en el registro del { $when }: allí se quedan, y ese registro se podrá seguir deshaciendo. Los mods, mundos y ajustes en sí no cambiarán, pero este cambio ya no se podrá deshacer.
history-delete-go = { common-delete-forever }

history-unfinished = sin terminar: Modivi se cerró a mitad de los cambios. “{ history-undo }” también quita lo que ya se había instalado.

history-bulk-hint = — marca algunos para dejar varios como estaban o borrar sus copias de una vez

history-bulk-undo = Dejar como estaba ({ $n })
    .tip = Dejar como estaban los cambios marcados, uno por uno, del más nuevo al más viejo

history-bulk-delete = Borrar copias ({ $n })
    .tip = Borrar para siempre las copias de los cambios marcados. Después estos cambios ya no se podrán deshacer.

history-undo-many = ¿Dejar como estaban { $n } { $n ->
        [one] cambio
       *[other] cambios
    }?
    .note = Se desharán uno por uno, del más nuevo al más viejo. Si uno no se deshace del todo, no tocaré los demás, para que no se mezclen los archivos. Los archivos que aparecieron después de estos cambios no se borrarán: también irán a copias.

history-undo-task = Dejar como estaba: { $what }

history-delete-many = ¿Borrar para siempre las copias de { $n } { $n ->
        [one] cambio
       *[other] cambios
    } y liberar { $size }?
    .text = Tus mods, mundos y ajustes no cambian. Pero estos cambios ya no se podrán deshacer.
    .shared = Algunos de sus archivos también están en otras entradas: allí se quedan, y esas entradas se podrán deshacer. Tus mods, mundos y ajustes no cambian, pero estos cambios ya no se podrán deshacer.

history-newer-change = Algunos archivos cambiaron después. Si restauras solo la copia anterior, pueden quedar dos versiones en el juego.

history-instance-limit = La instalación desaparecerá de Modrinth App. Si vuelves a deshacer, solo se restaurarán los archivos.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } de { $from } a { $to }
# The game's memory in GB, before and after.
history-said-memory = memoria del juego de { $from } a { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = ajustes de { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = ajustes de { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = opciones del juego — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Distancia de simulación
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Versiones anteriores recuperadas: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Por qué: { $why }
