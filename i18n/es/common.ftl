common-quote = “{ $text }”
common-list-sep = {", "}

common-close = Cerrar

common-cancel = Cancelar

common-back = Atrás

common-stop = Detener
common-pause = Pausa

common-beta = Beta
    .text = Esta sección es nueva: funciona, pero todavía está cambiando y puede tener errores.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Orden
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Detalles

common-memory-unknown = No se pudo saber cuánta memoria tiene el ordenador.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] “Instalar cliente” (“Install client”)
       *[other] “Install client”
    }
common-install-server = { $loader ->
        [NeoForge] “Instalar servidor” (“Install server”)
       *[other] “Install server”
    }

common-group-off = Los tienes, pero desactivados: activar

common-close-game-first = Primero cierra el juego: reescribe sus propias opciones al cerrarse.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Como en el ordenador
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = de { $from } a { $to }

common-bulk-all = Seleccionar todo

common-bulk-picked = Seleccionados: { $n }

common-bulk-clear = Quitar la selección

# Undo or delete a backup that is no longer there.
common-backup-missing = Esta copia no está disponible. Puede que ya se haya eliminado o que el cambio ya se haya deshecho.

# Gallery and mod screenshots.
common-picture = Imagen { $n } de { $total }

# Shared action on two pages.
common-delete-forever = Borrar para siempre

# Shared action on two pages.
common-check-again = Revisar de nuevo
