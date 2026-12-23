

windows-undo = Deshacer
windows-tick-all = Marcar todo
windows-untick-all = Desmarcar todo

windows-toast-done = Listo
windows-toast-done-n = Listo: { $n } { $n ->
        [one] cambio
       *[other] cambios
    }
windows-toast-failed = { $line } (cambios en total: { $n })
windows-toast-cancel = Cancelar
windows-toast-undo-tip = Dejarlo como estaba: los archivos esperan en la copia de seguridad
windows-toast-hide = Ocultar

windows-undo-title = ¿Dejarlo como estaba?
windows-undo-toast-note = Lo que haya aparecido después de este cambio no se borrará: irá a la copia de seguridad.

windows-news = Novedades:
windows-news-of = Novedades: { $name }
windows-news-fold = Novedades
windows-careful = Cuidado
windows-peek-waiting = Comprobando si algo se rompería tras la actualización…
windows-peek-failed = No se pudo comprobar qué se rompería: { $error }
windows-peek-fine = Comprobado: según lo que dicen los propios mods, tras la actualización no se rompe nada.
windows-peek-breaks = Lo dicen las propias versiones nuevas: con lo que tienes instalado, el juego no arrancará.
windows-peek-after = Tras actualizar: { $problem }
windows-peek-update-too = Actualizar también “{ $name }”
windows-peek-hold = Por ahora no actualizar “{ $name }”
    .tip = Quitaré la marca. Lo actualizarás más tarde, cuando salgan versiones adecuadas de los demás mods
windows-peek-unread = No se pudieron leer todas las versiones nuevas: { $errors }
windows-kept = Lo dejaré como está ({ $n })
windows-close-launcher = Antes de esto cierra el juego y el launcher de Minecraft.
windows-close-game = El juego está abierto ahora: todo se pondrá cuando lo cierres. Si algo sale mal, puedes dejarlo todo como estaba en “{ history-title }”.
windows-back-anytime = Si algo sale mal, puedes dejarlo todo como estaba en “{ history-title }”.
windows-close-server = Antes de esto detén el servidor. Si algo sale mal, puedes dejarlo todo como estaba en “{ history-title }” de este servidor.
windows-ok-count = { $ok } ({ $n })
windows-strange = { $n ->
    [one] ¿Instalar un mod que no es de Modrinth?
   *[other] ¿Instalar mods que no son de Modrinth?
}
    .ok = Instalar
    .wait = Espera un par de segundos y lee lo que pone aquí
    .text = Un mod es un programa: en el juego puede hacer en el ordenador lo mismo que cualquier programa. { $n ->
        [one] Este archivo no es de Modrinth y Modivi no tiene con qué compararlo:
       *[other] Estos archivos no son de Modrinth y Modivi no tiene con qué compararlos:
    }
    .trust = { $n ->
        [one] Instálalo
       *[other] Instálalos
    } solo si confías en la persona que { $n ->
        [one] te lo pasó.
       *[other] te los pasó.
    }
    .antivirus = Antes de instalarlos, el antivirus comprobará cada archivo.
    .antivirus-off = El antivirus está apagado o no hay ninguno, así que no puede comprobar los archivos.
    .antivirus-none = En este ordenador, Modivi no puede comprobar archivos con un antivirus.
windows-danger = { $n ->
    [one] El antivirus encontró un mod peligroso
   *[other] El antivirus encontró mods peligrosos
}
    .text = { $n ->
        [one] El antivirus comprobó un mod que no es de Modrinth y encontró algo peligroso en él. Modivi no lo instaló:
       *[other] El antivirus comprobó mods que no son de Modrinth y encontró algo peligroso en ellos. Modivi no los instaló:
    }
    .advice = Mejor no aceptes más archivos de la persona de la que { $n ->
        [one] vino este, y no lo abras por tu cuenta.
       *[other] vinieron estos, y no los abras por tu cuenta.
    }
    .ok = Entendido

windows-viewer-count = { $n } de { $all }
windows-viewer-next = Siguiente
windows-toast-in = { $what } (en «{ $game }»)

windows-way-own = Como instalación aparte
    .tip = Su propia carpeta: sus propios mods, ajustes y mundos. Tu juego no cambia.
windows-way-add = Añadir a mis mods
    .tip = Los mods del pack se suman a los tuyos en «{ $game }». Tus mods se quedan.
windows-way-advice = recomendado
windows-way-name = Nombre
windows-way-folder = Carpeta
windows-way-other-folder = Otra carpeta…
windows-way-mine = Usar mis ajustes del juego: controles, idioma, sonido y lista de servidores
windows-way-will = Qué pasará
windows-way-will-install = El launcher de Minecraft tendrá la instalación «{ $name }» con su propia carpeta de juego.
windows-way-will-plain = El launcher descarga el juego en el primer inicio.
windows-way-will-loader = Modivi pondrá ahí { $loader } { $version } para Minecraft { $mc }. El launcher descarga el juego en el primer inicio.
windows-way-will-files = En la carpeta { $n ->
    [one] irá { $n } archivo
   *[other] irán { $n } archivos
} del pack.
windows-way-will-remove = Puedes quitar toda esta instalación en «{ games-title }»: no se borra nada, la carpeta va a las copias.
windows-way-line = •  { $line }
windows-way-what = Qué tomar: { $n } de { $total }
windows-way-launcher = Cierra el launcher de Minecraft si está abierto: reescribe su lista de instalaciones.
windows-way-ok = Crear instalación
windows-toast-show = Mostrar
windows-way-where = Dónde jugar
windows-way-official = { games-official }
windows-way-will-modrinth = La Modrinth App aún no ha instalado este juego en tu equipo, así que ella misma abre el pack: instala el juego y crea con él una instalación al momento.
windows-way-will-theirs = { $launcher } descarga los mods y el propio juego. La nueva instalación aparece en «{ games-title }» en cuanto vuelvas a Modivi; se quita en el propio { $launcher }.
windows-way-open = Abrir en { $launcher }
windows-way-opened = { $launcher } se abre con el pack
windows-way-not-opened = No se pudo abrir { $launcher }
windows-way-will-install-in = { $launcher } tendrá la instalación «{ $name }».
windows-way-will-their-loader = { $launcher } descarga { $loader } { $version } para Minecraft { $mc } y el propio juego en el primer inicio.
windows-way-will-their-plain = { $launcher } descarga el propio juego en el primer inicio.
windows-way-will-remove-in = Puedes quitar esta instalación en el propio { $launcher }.
windows-way-close = Cierra { $launcher } si está abierto: Modivi escribe la nueva instalación en su lista.
windows-way-will-their-ready = { $launcher } ya tiene Minecraft { $mc } con { $loader } { $version }: la instalación queda lista para jugar al momento.

windows-way-archive = El iniciador abrirá todo el archivo, incluidos los mods ajenos a Modrinth. Modivi no los analizará con el antivirus. Abre solo paquetes de confianza.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Salió { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Salió { $ago }](term-fresh), pero «{ $name }» la necesita
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Todas estas actualizaciones salieron hace menos de un día y por eso no están marcadas. Puedes esperar a mañana o marcar lo que necesites.
       *[no] { $n } { $n ->
            [one] actualización salió hace menos de un día y por eso no está marcada. Si la necesitas ahora, márcala.
           *[other] actualizaciones salieron hace menos de un día y por eso no están marcadas. Si las necesitas ahora, márcalas.
        }
    }
