# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Se quita al recortar
world_trim-here-picked = Se quita: marcado a mano
world_trim-here-important = Se quita: marcado a mano, aunque aquí hay algo importante
world_trim-here-pinned = Se queda: fijado a mano
world_trim-here-guarded = Se queda: hay algo importante cerca
world_trim-here-stays = { $n ->
        [0] Se queda: por tiempo no se quita nada
       *[other] Se queda: los jugadores estuvieron aquí más de { $n } min
    }
world_trim-here-recent = Se queda: alguien estuvo aquí hace poco
world_trim-here-played = Se queda: a no más de { $n } { $n ->
        [one] chunk
       *[other] chunks
    } de donde se jugó
world_trim-here-finished = Se queda: el juego terminó este lugar
world_trim-here-unreadable = Se queda: no se pudo leer

## The ways to trim
world_trim-ways = Cómo recortar
world_trim-way-gentle = Con cuidado
    .text = Solo los bordes sin terminar del mundo, que el juego empezó y dejó.
world_trim-way-usual = Normal
    .text = Donde los jugadores estuvieron menos de { $minutes } min, a más de { $margin } { $margin ->
        [one] chunk
       *[other] chunks
    } de donde jugaron. No toca { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } alrededor de lo importante.
world_trim-way-strong = Fuerte
    .text = Donde los jugadores estuvieron menos de { $minutes } min. No toca { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } alrededor de lo importante.
world_trim-way-stronger = Muy fuerte
    .text = Donde los jugadores estuvieron menos de { $minutes } min. No toca { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } alrededor de lo importante.
world_trim-way-own = Propio
    .text = Como está en “{ world_trim-tune }”.
world_trim-tune = Ajustar
world_trim-tune-edges = Con “{ world_trim-way-gentle }” no cuentan el tiempo ni la antigüedad: solo se quitan los bordes sin terminar.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Este chunk se queda, digan lo que digan las reglas
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Este chunk se quita, aunque las reglas lo dejen
world_trim-card-rules = Como decidan las reglas
    .tip = Se quita o se queda, como decidan las reglas de arriba

## Trimming
world_trim-title = Recortar el terreno
    .text = Quita del mundo los lugares donde casi no estuvieron los jugadores, y el mundo se hace más pequeño. Si luego alguien va allí, el juego vuelve a crear esos lugares tal como eran antes de los jugadores.
world_trim-time = { $n ->
        [0] No quitar nada por tiempo
       *[other] Quitar donde los jugadores estuvieron menos de { $n } min
    }
world_trim-radius = No tocar alrededor de jugadores, camas, marcas y lo valioso: { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ({ $blocks } bloques)
    .tip = Un chunk es un trozo del mundo de 16 × 16 bloques. Los cofres y barriles solo protegen su propio chunk.
world_trim-margin = { $n ->
        [0] Sin margen alrededor de donde se jugó
       *[other] Alrededor de donde se jugó quedan { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
    }
    .tip = Lugares donde los jugadores pasaron al menos el tiempo de arriba. El terreno a su alrededor se ve desde allí, y el juego y los mods lo crean igualmente alrededor del jugador. Los bordes sin terminar se van también aquí.
world_trim-margin-from = { $who ->
        [mod] { $name } crea terreno hasta { $far } { $far ->
                [one] chunk
               *[other] chunks
            } alrededor del jugador.
        [lan] { $name } crea terreno hasta { $far } { $far ->
                [one] chunk
               *[other] chunks
            } alrededor del jugador cuando el mundo se abre con “Abrir en LAN” o está en un servidor.
       *[game] El juego crea terreno hasta { $far } { $far ->
                [one] chunk
               *[other] chunks
            } alrededor del jugador: así está su opción “Renderizado”.
    }
world_trim-opened = Conservar cofres abiertos
    .tip = Lugares donde alguien solo abrió un cofre y se fue. Si lo desmarcas, también pueden irse, y allí volverá a haber cofres cerrados.
world_trim-age = { $n ->
        [0] Da igual cuándo estuvo alguien por última vez
        [7] Y donde nadie estuvo en una semana
        [30] Y donde nadie estuvo en un mes
        [90] Y donde nadie estuvo en tres meses
        [180] Y donde nadie estuvo en medio año
        [365] Y donde nadie estuvo en un año
       *[other] Y donde nadie estuvo en { $n } días
    }
    .tip = Los lugares donde alguien estuvo hace poco se quedan, aunque pasara poco tiempo allí.
world_trim-all = En todas las dimensiones
    .tip = { world_trim-ask-all }
world_trim-hand = Marcar a mano
    .text = Elige “{ world_trim-tool-keep }” o “{ world_trim-tool-cut }” y pasa el ratón por el mapa. O haz clic en un chunk y decide en su tarjeta.
world_trim-tool-look = Mirar
world_trim-tool-keep = Conservar
world_trim-tool-cut = Quitar
world_trim-tool-erase = Borrar marcas
world_trim-brush = Pincel:
world_trim-brush-frame = Marco
    .tip = Arrastra un marco o haz clic en dos esquinas. Con el teclado, pulsa Enter en cada esquina. Las flechas mueven el centro un chunk. Esc cancela la primera esquina.
world_trim-hand-count = Fijados: { $keep }, quitar a mano: { $cut }
world_trim-hand-clear = Borrar las marcas
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Deshacer
    .tip = Deshacer: { $step }
    .none = No hay nada que deshacer.
world_trim-redo = Rehacer
    .tip = Rehacer: { $step }
    .none = No hay nada que rehacer.
    .keys = { $redo } o { $also }
world_trim-undone = Deshecho: { $step }
world_trim-redone = Rehecho: { $step }
world_trim-undo-trimmed = El recorte ya está escrito en el mundo: se deshace en “{ history-title }”.
# A step; $n: the chunks it changed.
world_trim-step-keep = “{ world_trim-tool-keep }” en { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-cut = “{ world_trim-tool-cut }” en { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-erase = “{ world_trim-tool-erase }” en { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-rules = “{ world_trim-card-rules }” en { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-clear = “{ world_trim-hand-clear }”
world_trim-step-spare = “{ world_trim-spare }” en { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = “{ $way }”
world_trim-step-tune = un cambio en “{ world_trim-tune }”
world_trim-key-stays = Se queda
world_trim-key-goes = Se quita
world_trim-key-guarded = Se queda: algo importante cerca
world_trim-key-pinned = Fijado a mano
world_trim-key-picked = Quitar a mano
world_trim-key-important = Quitar a mano, pero ahí hay algo importante
world_trim-plan-chunks = Se { $n ->
        [one] quita { $n } chunk
       *[other] quitan { $n } chunks
    } de { $all }
world_trim-plan-size = El terreno del mundo será { $size } más pequeño
world_trim-plan-backup = Los archivos viejos van primero a la copia de seguridad, para poder deshacer el recorte.
world_trim-plan-unreadable = Chunks que no se pudieron leer: { $n }. No se tocan.
world_trim-warn = { $n ->
        [one] En un lugar marcado a mano hay algo importante
       *[other] En lugares marcados a mano hay algo importante
    }
world_trim-warn-time = Los jugadores estuvieron allí hasta { $time }
world_trim-warn-mark = Cerca: { $what }
world_trim-warn-near = Hay algo valioso cerca
world_trim-warn-finds = Allí hay: { $what }
world_trim-spare = No quitar lo importante
    .tip = Quitar la marca “{ world_trim-tool-cut }” de los lugares con algo importante. Se quedarán.
world_trim-show = Mostrar
    .tip = Mostrar estos lugares en el mapa
world_trim-spared = { $n ->
        [one] Se queda { $n } chunk con algo importante
       *[other] Se quedan { $n } chunks con algo importante
    }
world_trim-shown = Lugares con algo importante: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-trimming = Recortando: { $done } de { $all }
world_trim-go = Recortar…
    .reading = Primero hay que terminar de leer el mundo
    .none = No hay nada que quitar: mueve el control o marca lugares a mano
    .game = Primero cierra el juego
    .elsewhere = Este mundo está en la carpeta de otro juego. Elige ese juego en Modivi y entonces podrás recortarlo
world_trim-game-open = El juego está abierto: ciérralo y vuelve a intentarlo.
world_trim-done = { $n ->
        [one] Se quitó { $n } chunk
       *[other] Se quitaron { $n } chunks
    }, el terreno del mundo es { $size } más pequeño
world_trim-skipped = Archivos sin tocar: { $n }.
world_trim-stopped = El juego está abierto. Se detuvo el recorte. Los demás archivos siguen intactos.

## The question before trimming
world_trim-ask = ¿Recortar “{ $name }”?
world_trim-ask-what = En “{ $place }” se { $n ->
        [one] quitará { $n } chunk
       *[other] quitarán { $n } chunks
    }. El terreno del mundo será { $size } más pequeño.
world_trim-ask-all = Se recortarán todas las dimensiones. Los chunks protegidos se conservan en todas las dimensiones. La selección manual para borrar solo se aplica aquí.
world_trim-ask-again = Cuando alguien vuelva a esos lugares, el juego los creará de nuevo tal como eran antes de los jugadores: sin construcciones ni huellas.
world_trim-ask-backup = Los archivos viejos van a la copia de seguridad. El espacio en disco se libera cuando borres esa copia en “{ history-title }” o en “{ space-title }”.
world_trim-ask-undo = Puedes deshacerlo en “{ history-title }”. Mejor antes de volver a jugar en este mundo: deshacer devuelve estas partes del mundo enteras, tal como están ahora.
world_trim-ask-go = Recortar
world_trim-ask-wait = Espera unos segundos y vuelve a mirar lo que se quita

world_trim-close = ¿Detener el recorte y cerrar Modivi tras guardar esta región? Puedes deshacer los cambios en “{ history-title }”.
world_trim-discard = ¿Cerrar y perder las marcas manuales de recorte de todas las dimensiones?
world_trim-finishing = Terminando de guardar esta región…
world_trim-cancelled = Recorte detenido. Las demás regiones siguen intactas.
world_trim-busy = Espera a que terminen los cambios en cola.
