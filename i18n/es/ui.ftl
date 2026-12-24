ui-tag-beta = {" "}(beta)
ui-tag-alpha = {" "}(alfa)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Mayús

ui-short-list = { $names } y { $rest } más
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, actualizaciones: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Estará disponible en { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Espera { $n } { $n ->
        [one] segundo
       *[other] segundos
    } más: el botón funcionará cuando se llene la línea que tiene.
ui-waiting = Espera un momento
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n } %
ui-back-keys = También puedes pulsar Alt + flecha izquierda o el botón lateral “atrás” del ratón.

ui-failed-start = No se pudo

ui-category-adventure = Aventura
ui-category-cursed = Extraño
ui-category-decoration = Decoración
ui-category-economy = Economía
ui-category-equipment = Equipamiento
ui-category-food = Comida
ui-category-game-mechanics = Mecánicas de juego
ui-category-library = Bibliotecas
ui-category-magic = Magia
ui-category-management = Gestión
ui-category-minigame = Minijuegos
ui-category-mobs = Criaturas
ui-category-optimization = Optimización
ui-category-social = Social
ui-category-storage = Almacenamiento
ui-category-technology = Tecnología
ui-category-transportation = Transporte
ui-category-utility = Utilidades
ui-category-worldgen = Generación de mundo

ui-sides-both-optional = en el juego; en el servidor, si quieres
ui-sides-both = en el juego y en el servidor
ui-sides-client = solo en el juego: [mod del lado del cliente](term-client-mod)
ui-sides-server = solo en el servidor: [mod del lado del servidor](term-server-mod)
ui-sides-client-plain = solo en el juego
ui-sides-server-plain = solo en el servidor

ui-count-millions = { $whole },{ $tenth } M
ui-count-thousands = { $n } mil
ui-thousands = {"."}

ui-size-gb = { $whole },{ $tenth } GB
ui-size-mb = { $n } MB
ui-size-kb = { $n } KB

ui-day = { $day } de { $month ->
        [1] enero
        [2] febrero
        [3] marzo
        [4] abril
        [5] mayo
        [6] junio
        [7] julio
        [8] agosto
        [9] septiembre
        [10] octubre
        [11] noviembre
        [12] diciembre
       *[other] {""}
    }

ui-ago-now = ahora mismo
ui-ago-minutes = hace { $n } { $n ->
        [one] minuto
       *[other] minutos
    }
ui-ago-hours = hace { $n } { $n ->
        [one] hora
       *[other] horas
    }
ui-ago-days = hace { $n } { $n ->
        [one] día
       *[other] días
    }

ui-files = { $n } { $n ->
        [one] archivo
       *[other] archivos
    }

ui-size-mb-tenths = { $whole },{ $tenth } MB
ui-retry = Reintentar
ui-details = Detalles
ui-copy = Copiar

ui-wait-skip = No esperar más
    .tip = El botón funcionará enseguida, y la pregunta seguirá. Puedes volver a activar la espera en “{ setup-title }”.
