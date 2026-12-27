# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Negro
        [cat-black] Blanco y negro
        [cat-british_shorthair] Británico de pelo corto
        [cat-calico] Calicó
        [cat-jellie] Jellie
        [cat-persian] Persa
        [cat-ragdoll] Ragdoll
        [cat-red] Anaranjado
        [cat-siamese] Siamés
        [cat-tabby] Atigrado
        [cat-white] Blanco
        [wolf-ashen] Ceniciento
        [wolf-black] Negro
        [wolf-chestnut] Castaño
        [wolf-pale] Pálido
        [wolf-rusty] Rojizo
        [wolf-snowy] Níveo
        [wolf-spotted] Manchado
        [wolf-striped] Rayado
        [wolf-woods] Del bosque
        [frog-cold] Fría
        [frog-temperate] Templada
        [frog-warm] Cálida
       *[other] { $name }
    }

## The tab

advancements-reading = Leyendo los progresos del juego y de los mods…
advancements-lost = No se ha encontrado el archivo del juego, y en él están los nombres y las condiciones de los progresos. Inicia el juego una vez y abre el mundo de nuevo.
advancements-old = En esta versión del juego aún no hay progresos de este tipo: aparecieron en la versión 1.12.
advancements-empty = En este juego no hay ningún progreso con nombre.
advancements-page-left = Lo que falta
advancements-page-days = Historial
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Resumen del mundo…
    .tip = Una imagen de recuerdo o para los amigos: una vista de este mundo, cifras y progresos.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Progresos de: { $name }
advancements-you = eres tú
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Otros jugadores

## The tiles and the lists

advancements-all = Todo junto
advancements-of = { $n } de { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = { $n ->
        [one] { $n } mod más
       *[other] { $n } mods más
    }
advancements-rest = { $n } más
advancements-nearly = Casi listo
advancements-nearly-none = Todavía no hay nada empezado. Elige arriba el juego o un mod para ver todo lo que se puede lograr.
advancements-hidden = Progresos ocultos: { $n }. El juego los mostrará cuando se consigan.
advancements-unknown = { $n ->
        [one] Hay { $n } progreso más conseguido, pero su nombre no está aquí: seguramente es de un mod que ahora no está
       *[other] Hay { $n } progresos más conseguidos, pero sus nombres no están aquí: seguramente son de mods que ahora no están
    } en el juego.

## One advancement

advancements-done = conseguido
advancements-done-on = conseguido el { $date }
advancements-date = { $date } de { $year }
advancements-not-yet = aún no
advancements-left = { $n ->
        [one] falta { $n }
       *[other] faltan { $n }
    }
advancements-found = { $n } de { $all } listo
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Falta: { $names }
advancements-lacking = Qué falta
advancements-any = Sirve cualquiera
advancements-or = { $a } o { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } o cualquiera de los otros { $n }
advancements-show = Mostrar
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] falta comer
        [beat] falta derrotar
        [breed] falta criar
        [tame] falta domesticar
        [get] falta conseguir
        [make] falta hacer
        [put] falta colocar
       *[visit] falta visitar
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] bloque
       *[other] bloques
    } hacia el { $dir ->
        [n] norte
        [ne] noreste
        [e] este
        [se] sureste
        [s] sur
        [sw] suroeste
        [w] oeste
       *[nw] noroeste
    }
advancements-land-here = aquí al lado
advancements-land-seen = está en el terreno explorado
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = no está en el terreno explorado
advancements-land-under = bajo tierra, no se ve en el mapa
advancements-land-looking = buscando en el mapa…
advancements-fair = El juego limpio está activado: solo se busca donde ya han estado los jugadores.

## The days

advancements-days-none = Aquí aparecerán los días en que se consiguieron progresos.
advancements-day = { $n } { $n ->
        [one] progreso
       *[other] progresos
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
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
       *[12] diciembre
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] lunes
        [2] martes
        [3] miércoles
        [4] jueves
        [5] viernes
        [6] sábado
       *[7] domingo
    }
