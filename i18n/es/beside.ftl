beside-way-move = Pasar
    .about = Este mismo juego será { $to }. Si cambias de idea, lo recuperas con un botón.
beside-way = Instalar al lado
    .about = La { $from } se queda como está y la { $to } será una instalación aparte con su propia carpeta.
beside-title = ¿Instalar Minecraft { $to } al lado?
beside-worlds = Copiaré mundos al juego nuevo
    .about = En { $from } se quedan como están. A partir de ahí son mundos distintos: lo que construyas en uno no aparecerá en el otro.
beside-reading = Mirando los mundos y los ajustes…
beside-lost = { $count ->
        [1] En la copia del mundo { $worlds }
       *[other] En las copias de los mundos { $worlds }
    } desaparecerán las cosas de { $mods }: { $n ->
        [1] ese mod aún no ha salido
       *[other] esos mods aún no han salido
    } para la { $to }.
beside-takes = QUÉ MÁS LLEVAR DE LA { $from }
beside-take-own = Opciones del juego y lista de servidores
beside-take-mods = Ajustes de los mods
beside-take-packs = Paquetes de recursos y shaders: { $n }
beside-take-marks = Mapas, puntos de referencia y esquemas de los mods
beside-down = descargaré
    .about = tienen versión para la { $to }
beside-keep = copiaré
    .about = seguramente funcionarán
beside-gone = no pondré
    .about = aún no están para la { $to }
beside-names = { $names }.
beside-gone-names = { $names }. En la { $from } { $n ->
        [1] se queda.
       *[other] se quedan.
    }
beside-wait = Esperarlos: en “{ main-nav-home }” se verá cuándo salen
beside-room = Todo junto ocupará hasta { $need }; en el disco hay { $free } libres
beside-short = Todo junto ocupará hasta { $need }; en el disco faltan { $lack }. Quita la marca de lo que no necesites o libera espacio.
beside-close-game = Antes de esto cierra el juego.
beside-rest = mods y ajustes
beside-carried = Copiado todo lo marcado de la { $version }
beside-made = Minecraft { $to } está instalado al lado de { $from }
beside-made-official = En el launcher de Minecraft ahora está la instalación “{ $name }”. El juego en sí lo descargará la primera vez que pulses “Jugar”.
beside-made-theirs = En { $launcher } ahora está la instancia “{ $name }”. El juego en sí lo descargará la primera vez que la inicies.
beside-made-mods = Tiene { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }{ $own ->
        [yes] {" "}y tus opciones del juego.
       *[no] .
    }
beside-made-worlds = { $n ->
        [1] Copiado el mundo { $names }.
       *[other] Copiados los mundos { $names }.
    }
beside-made-old = La { $from } no ha cambiado: los mismos mods, ajustes y mundos.
beside-made-failed = { $n ->
        [one] { $n } mod no se descargó
       *[other] { $n } mods no se descargaron
    }. Puedes descargar lo que falta en “{ queue-title }”, con “{ ui-retry }”.
beside-made-gone = Aún no están para la { $to }: { $names }. En el juego nuevo no { $n ->
        [1] está
       *[other] están
    }{ $wait ->
        [yes] ; en “{ main-nav-home }” se verá cuándo { $n ->
            [1] sale.
           *[other] salen.
        }
       *[no] .
    }
beside-made-now = Modivi muestra ahora la { $from }. Puedes cambiar cuando quieras: pulsa el nombre del juego en “{ main-nav-home }”.
beside-made-open = Abrir la { $to } en Modivi
beside-made-stay = Quedarme en la { $from }
beside-remove-theirs = La instancia desaparecerá de { $launcher }: sus mods, ajustes y mundos pasan a las copias de Modivi. No se borra nada; puedes recuperarla en “{ history-title }”.
beside-played = En estos mundos ya se ha jugado allí
    .about = Se irán con la carpeta. En la { $from } quedan los mundos de antes, sin lo construido en el juego nuevo.
