# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Resumen del mundo
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to } de { $year }
       *[no] { $from } de { $since } – { $to } de { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] progreso
       *[other] progresos
    } { $mods ->
        [yes] en el juego y los mods
       *[no] en el juego
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minutos en el mundo
           *[hours] Horas en el mundo
        }
        [way] Recorrido
        [foot] A pie
        [swum] Nadando
        [elytra] Con élitros
        [horse] A caballo
        [boat] En barca
        [rail] En vagoneta
        [mined] Bloques picados
        [diamonds] Mena de diamante picada
        [mobs] Criaturas vencidas
        [deaths] Muertes
        [jumps] Saltos
        [bred] Animales criados
        [fish] Peces pescados
        [trades] Tratos con aldeanos
       *[slept] Noches en una cama
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] minuto en el mundo
               *[other] minutos en el mundo
            }
           *[hours] { $n ->
                [one] hora en el mundo
               *[other] horas en el mundo
            }
        }
        [way] { $unit ->
            [km] km recorridos
           *[m] m recorridos
        }
        [foot] { $unit ->
            [km] km a pie
           *[m] m a pie
        }
        [swum] { $unit ->
            [km] km nadando
           *[m] m nadando
        }
        [elytra] { $unit ->
            [km] km con élitros
           *[m] m con élitros
        }
        [horse] { $unit ->
            [km] km a caballo
           *[m] m a caballo
        }
        [boat] { $unit ->
            [km] km en barca
           *[m] m en barca
        }
        [rail] { $unit ->
            [km] km en vagoneta
           *[m] m en vagoneta
        }
        [mined] { $n ->
            [one] bloque picado
           *[other] bloques picados
        }
        [diamonds] { $n ->
            [one] mena de diamante picada
           *[other] menas de diamante picadas
        }
        [mobs] { $n ->
            [one] criatura vencida
           *[other] criaturas vencidas
        }
        [deaths] { $n ->
            [one] muerte
           *[other] muertes
        }
        [jumps] { $n ->
            [one] salto
           *[other] saltos
        }
        [bred] { $n ->
            [one] animal criado
           *[other] animales criados
        }
        [fish] { $n ->
            [one] pez pescado
           *[other] peces pescados
        }
        [trades] { $n ->
            [one] trato con aldeanos
           *[other] tratos con aldeanos
        }
       *[slept] { $n ->
            [one] noche en una cama
           *[other] noches en una cama
        }
    }

## The window: what is on the picture

recap-numbers = Cifras
recap-numbers-none = El juego aún no ha contado nada de este jugador. Las cifras aparecerán tras los primeros minutos en el mundo.
recap-feats-none = Este jugador aún no tiene progresos.
# Over the list. $most: no more find room on the picture.
recap-picked = Selección: { $n } de { $most }
recap-picked-all = Selección: { $most } de { $most }, no caben más
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Fondo
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Casa
        [start] Punto de aparición
        [loved] Lugar favorito
        [last] Último lugar
       *[map] Mapa
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] junto a tu cama
           *[no] junto a la cama del jugador
        }
        [start] donde empieza el mundo
        [last] { $you ->
            [yes] donde saliste del mundo
           *[no] donde el jugador salió del mundo
        }
        [map-home] desde arriba, alrededor de casa
       *[map] desde arriba
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] donde más tiempo pasaste
       *[no] donde se pasó más tiempo
    }
recap-own = Elegir una vista…
recap-own-about = abrir el mundo y buscarla
recap-shot = Captura de pantalla…
recap-shot-about = hecha en el juego (F2)
# The same place from another side.
recap-other = Otro ángulo
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Amanecer
        [day] Día
        [dusk] Atardecer
       *[night] Noche
    }
# For a screen reader: the button above.
recap-hour-is = Hora del día: { $hour }
recap-looking = Buscando una buena vista…
recap-drawing = Dibujando la vista…
recap-no-3d = La tarjeta gráfica no puede dibujar este mundo en 3D, así que el fondo puede ser el mapa o una captura de pantalla.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = No se pudo abrir esta captura: { $error }
recap-shot-kind = no es una imagen PNG o JPG
recap-shot-big = la imagen es demasiado grande
# The title of the system's window that picks a file.
recap-shot-pick = Captura de pantalla

## Finding a view oneself, in the world's 3D map

recap-own-hint = Busca una vista que te guste. En la imagen saldrá lo que hay dentro del marco.
recap-own-take = Usar esta vista
recap-own-leave = Volver sin ella

## Done with it

recap-copy = Copiar
recap-copied = Imagen copiada: puedes pegarla en un chat.
recap-save = Guardar imagen
# $file: the picture's name.
recap-saved = La imagen está en “Descargas”: { $file }
recap-save-failed = No se pudo guardar la imagen: { $error }
recap-show = Mostrar en la carpeta
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Imagen. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Resumen del mundo
