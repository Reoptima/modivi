main-logo-tip = Modivi — del latín modus vivendi, “forma de convivir”: para que los mods convivan bien entre sí
main-help-tip = Cómo usar el programa: un tutorial corto
main-lang-tip = Idioma
main-tagline = orden en los mods y mundos de Minecraft
main-game = Juego
    .none = No se encontró
    .tip = La instalación cuyos mods revisa Modivi. Suele ser la última con la que jugaste.
    .tip-others = Qué instalación revisar: del launcher de Minecraft o de otro launcher.
main-game-instance = { $name } ({ $launcher })
main-play = Jugar
    .open = Juego abierto
main-play-running = El juego ya está abierto
main-play-lost = Abriré { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] el launcher de Minecraft
    }. Pero por ahora no entres en { $place }: ahí se jugó con “{ $name }” y ahora no está, así que todo lo que venía de él se perderá. Cómo arreglarlo, lo verás en la página “Mi juego”.
main-play-errors = Abriré { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] el launcher de Minecraft
    }. Pero antes arregla { $n } { $n ->
        [one] error
       *[other] errores
    } en la página “Mi juego”: por { $n ->
        [one] él
       *[other] ellos
    } puede que el juego no arranque.
main-play-ready = { $launcher ->
        [prism] Abriré Prism Launcher: ahí inicia la instancia “{ $game }”
        [modrinth] Abriré Modrinth App: ahí inicia la instancia “{ $game }”
        [curseforge] Abriré CurseForge App: ahí inicia la instancia “{ $game }”
        [atlauncher] Abriré ATLauncher: ahí inicia la instancia “{ $game }”
       *[official] Abriré el launcher de Minecraft: ahí pulsa “Jugar”
    }
main-launcher-opening = Abriendo { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] el launcher de Minecraft
    }…
main-launcher-failed = No se pudo abrir { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] el launcher de Minecraft
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] El launcher de Minecraft
    } no está en este ordenador. Ábrelo tú.
main-refresh = Revisar de nuevo
    .tip = Volver a mirar los archivos y las actualizaciones
main-checked = { $n ->
        [0] Aún no hay nada que revisar
        [one] Revisado { $n } archivo en { $whole },{ $tenths } s
       *[other] Revisados { $n } archivos en { $whole },{ $tenths } s
    }
main-offline = Sin conexión con Modrinth: no se revisaron las actualizaciones
main-offline-down = Modrinth no funciona ahora mismo: no se revisaron las actualizaciones
main-offline-closed = Modrinth no deja entrar desde esta red: no se revisaron las actualizaciones
main-offline-busy = Modrinth pide esperar un minuto: no se revisaron las actualizaciones
main-offline-old = Modrinth ya no responde a esta versión de Modivi: actualiza Modivi
main-offline-clock = Parece que el reloj del ordenador no va bien: no se revisaron las actualizaciones
main-offline-swapped = Algo intercepta la conexión con Modrinth (un antivirus, la red de la escuela o del trabajo): no se revisaron las actualizaciones
main-offline-remembered = Los mods se muestran como Modrinth los conocía { $ago }.

main-nav-home = Mi juego
main-nav-build = Mis mods
main-nav-catalog = Buscar novedades
main-nav-crashes = Crasheos
main-nav-more = Más

main-running = El juego está abierto ahora
    .text = Puedes instalar y actualizar: todo se pondrá cuando cierres el juego.
main-loading = Mirando qué tienes instalado…

main-loader = ¿Actualizar { $loader } a { $version }?
    .ok = Actualizar
    .note = Haré lo mismo que el instalador de { $name }: añadiré la versión nueva y cambiaré tu instalación del launcher a ella. Los mods se quedan donde están.
    .note-own = Cambiaré en el archivo de esta versión solo las partes de { $name }; lo demás se quedará como estaba. Todas las instalaciones que inician esta versión tendrán el cargador nuevo. Tus mods se quedarán donde están.
main-memory = ¿Darle { $gb } GB de memoria al juego?
    .ok = Dar
    .note = Cambiaré en tu instalación del launcher de Minecraft solo la memoria (en “[Argumentos de JVM](term-jvm-args)”, el número después de -Xmx). Todo lo demás se queda igual.
main-close-launcher = Antes de esto cierra el launcher de Minecraft; si no, puede sobrescribir sus ajustes. Puedes dejarlo todo como estaba en “{ history-title }”.
main-update-files = { $kind ->
        [mods] ¿Actualizar { $n } { $n ->
            [one] mod
           *[other] mods
        }?
        [packs] ¿Actualizar { $n } { $n ->
            [one] paquete de recursos
           *[other] paquetes de recursos
        }?
        [shaders] ¿Actualizar { $n } { $n ->
            [one] shader
           *[other] shaders
        }?
        [datapacks] ¿Actualizar { $n } { $n ->
            [one] paquete de datos
           *[other] paquetes de datos
        }?
       *[files] ¿Actualizar { $n } { $n ->
            [one] archivo
           *[other] archivos
        }?
    }
    .ok = Actualizar
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Modivi comprobará la descarga y los mods activos antes de sustituir el archivo. Si surge un conflicto o no termina la comprobación, el mod se quedará como está.
main-back-files = { $n ->
        [1] ¿Volver a la versión antigua?
       *[other] ¿Volver a las versiones antiguas de { $n } archivos?
    }
    .ok = Volver
main-remove-files = ¿Quitar { $n } { $n ->
        [one] archivo
       *[other] archivos
    }?
    .ok = Quitar
main-remove-some = ¿Quitar lo seleccionado ({ $n })?
main-off-files = ¿Desactivar { $n } { $n ->
        [one] archivo
       *[other] archivos
    }?
    .ok = Desactivar igualmente
main-needed-by = De “{ $name }” dependen: { $users }. Sin él dejarán de funcionar.
main-worlds-risk = Se jugó con “{ $name }” en { $place }. Si entras ahí sin él, todo lo que viene de él (construcciones, objetos, criaturas) se perderá para siempre. Mientras no entres, no se ha perdido nada: puedes recuperar el mod.
main-update-line = { $name }: de { $from } a { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = ¿Hacer { $n } { $n ->
        [one] cambio
       *[other] cambios
    }?
    .ok = Hacer cambios
main-group-off = Modivi no puede arreglarlos solo: puedes desactivarlos
main-changes-left = { $n ->
        [one] Queda { $n } problema sin botón: en “{ main-nav-home }”, el propio problema dice qué hacer.
       *[other] Quedan { $n } problemas sin botón: en “{ main-nav-home }”, cada uno dice qué hacer.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Quitar “{ $name }” ({ $file })
main-change-off = Desactivar “{ $name }”
main-change-on = Activar “{ $name }”
# $to: the new version (may end with a mark like " (beta)").
main-change-update = Actualizar “{ $name }” a { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Modificar el archivo de ajustes { $file }
main-change-other = Otro arreglo

main-switch-stopped = No toqué los mods: el launcher se quedó en la versión anterior del juego

main-failed-error = No se pudo: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms
main-check-counts = mods { $mods }, bibliotecas { $libraries }, paquetes de recursos { $packs }, shaders { $shaders }, paquetes de datos { $datapacks }, en Modrinth { $known }
main-check-offline = Modrinth no está disponible: { $error }
main-check-error = ERROR
main-check-warning = AVISO
main-check-info = INFO
main-check-update = ACTUALIZ
main-check-crash = CRASHEO
main-check-page = Página del mod: { $url }
main-check-site = Sitio de { $loader }: { $url }
main-check-not-in-all = no entra en “Actualizar todo”
main-check-came-back = ya desapareció y volvió
main-check-quiet = no se repitió: partidas tranquilas desde entonces: { $n }
main-check-suspects = sospechosos: { $names }
main-check-changed = cambió desde la partida { $game }: { $list }
main-check-unchanged = cambió desde la partida { $game }: nada
main-check-button = botón

main-task-install = Instalar { $name }
main-task-installs = Instalar { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-updates = Actualizar { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-undo = Deshacer
main-task-changes = { $n } { $n ->
    [one] cambio
   *[other] cambios
}
main-why-version = Esto era para la versión { $was } del juego, pero ahora está instalada la { $now }. Mira la lista de mods: allí estarán las actualizaciones para la nueva versión.

main-play-after = Primero instalaré lo que hay en la cola y luego abriré el launcher yo mismo.
main-play-after-set = El juego se abrirá solo cuando todo esté instalado. Pulsa otra vez y no lo abriré.
main-game-named = Instalación: { $game }
main-why-needed = Ahora “{ $name }” lo necesitan: { $users }. Si aun así quieres quitarlo, pulsa “Quitar” otra vez en la lista de mods.

main-task-new-install = Crear la instalación “{ $name }”

main-why-copies-before = El mundo no se copió antes, así que después no he cambiado nada.
main-why-undo-before = El cambio anterior no se deshizo del todo, así que no toco el resto: si no, se mezclarían los archivos. Sin deshacer: { $n } { $n ->
        [one] cambio
       *[other] cambios
    }. Puedes deshacerlos otra vez en “{ history-title }”.

main-task-key = Cambiar una tecla

main-task-distance = Cambiar las distancias de renderizado y simulación

main-task-move = Paso a Minecraft { $mc }
main-task-copy-world = Copia del mundo “{ $name }”
main-task-world-back = Mundo “{ $name }” desde la copia
main-worlds-stopped = No recuperé los mundos desde sus copias: primero tiene que volver todo lo demás
