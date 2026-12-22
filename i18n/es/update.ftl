update-note = { $beta ->
        [0] Salió una nueva versión de Modivi: { $version }
       *[other] Salió una versión beta de Modivi: { $version }
    }

update-note-open = Novedades
update-note-compact =
    { $note }
    { $button }

update-note-getting = Descargando el nuevo Modivi… { $percent } %

update-note-ready = El nuevo Modivi está descargado y comprobado

update-window = { $beta ->
        [0] Nueva versión de Modivi: { $version }
       *[other] Nueva versión beta de Modivi: { $version }
    }

update-window-have = Ahora tienes la { $version }.

update-kicker = { $beta ->
        [0] Versión { $version }
       *[other] Versión beta { $version }
    }

update-news-none = Aquí no dice qué cambió.

update-go = Actualizar
    .tip = Descargaré la nueva versión de GitHub, comprobaré que esté completa y la pondré en lugar de esta. Esta se guarda hasta que la nueva arranque.

update-later = Más tarde

update-page = Página en GitHub
    .tip = Abrir esta versión en el sitio de GitHub

update-beta = Es una versión beta: está casi lista, pero a veces tiene errores. Si algo se rompe, puedes descargar la versión anterior de GitHub.

update-no-file = Aquí no hay un archivo listo para tu sistema. Puedes conseguirlo en la página de GitHub.

update-getting = Descargado { $done } de { $total }

update-cancel = { common-stop }

update-ready = Listo: la nueva versión está en su sitio y comprobada. ¿Reiniciar Modivi ahora?

update-ready-later = Si no es ahora, la nueva versión se abrirá sola la próxima vez que inicies Modivi.

update-restart = Reiniciar
    .busy = Espera a que terminen los cambios

update-not-now = { update-later }

update-restarting = Abriendo la nueva versión…

update-failed = No se pudo actualizar: { $error }

update-error-answer = GitHub respondió algo que no entiendo

update-error-busy = GitHub pide esperar: ahora mismo hay demasiadas preguntas desde este ordenador. Inténtalo dentro de una hora

update-error-sums = esta versión no tiene la lista para comprobar el archivo, y sin comprobarlo no lo pongo

update-error-damaged = el archivo descargado no coincide con el de GitHub: se estropeó por el camino. No cambié nada

update-error-folder = no tengo permiso para cambiar archivos en la carpeta donde está Modivi. Descarga la nueva versión desde la página de GitHub y ponla en lugar de esta

update-error-start = la nueva versión no arrancó, así que volví a poner la anterior

update-error-start-file = la nueva versión no arrancó. La anterior está aquí: { $file }. Quita “.old” de su nombre y volverá a funcionar

update-done = Modivi se actualizó: ahora tienes la versión { $version }

update-news-kicker = Novedades de la { $version }

update-news-title = Novedades de Modivi

update-news-again = Puedes volver a abrir este artículo en los ajustes.

update-news-ok = Entendido

update-section = Actualizaciones de Modivi

update-auto = Avisarme de nuevas versiones de Modivi

update-auto-hint = Una vez al día le pregunto a GitHub si salió una nueva versión. Solo la descargo si tú haces clic en “Actualizar”.

update-betas = Ofrecer también las versiones beta de Modivi
update-betas-hint = Las beta están casi listas, pero a veces tienen errores. Sin la marca, solo ofrezco versiones estables.
update-betas-stays = Modivi se quedará en esta versión beta hasta que salga una versión estable más nueva.

update-version = { $beta ->
        [0] Tienes la versión { $version }.
       *[other] Tienes la versión beta { $version }.
    }

update-check = Comprobar ahora
    .tip = Preguntar a GitHub si hay una nueva versión

update-found = { $beta ->
        [0] Salió la versión { $version }: ver las novedades
       *[other] Salió la versión beta { $version }: ver las novedades
    }

update-latest = Tienes la versión más nueva.

update-latest-stable = Todavía no hay una versión estable más nueva.

update-news-open = Novedades de la versión { $version }

update-check-failed = No se pudo comprobar: { $error }
