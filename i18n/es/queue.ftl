queue-more = Detalles
queue-go-on = Seguir
    .tip = Haré lo que falta y seguiré las descargas empezadas desde donde se quedaron.
queue-pause-tip = Pararé el trabajo: lo descargado se guarda y puedes seguir cuando quieras; las descargas siguen desde donde se quedaron.
queue-line-reading = Revisando el juego…
queue-line-pack = Mirando qué hay en el modpack…
queue-line-getting = Descargando { $first } · { $mb }
queue-line-getting-two = Descargando { $first } y { $second } · { $mb }
queue-line-getting-more = Descargando { $first } y { $n } más · { $mb }
queue-line-mb = { $got } de { $size }
queue-line-parts = en partes
    .tip = “{ setup-parts }” está activado: aquí las descargas se quedaban paradas, así que los archivos llegan en partes pequeñas. Es más lento, pero llega. Puedes desactivarlo en “{ setup-title }”.
queue-line-doing = { $task }…
queue-line-checking = Comprobando cómo ha salido…
queue-line-pausing = Pausando…
queue-line-paused = En pausa: { $task }
queue-line-paused-mb = En pausa: { $task } · { $mb }
queue-line-game = Cierra el juego y terminaré: { $task }
queue-line-launcher = Cierra el launcher de Minecraft y terminaré: { $task }
queue-line-offline = Se ha ido internet. Seguiré solo cuando vuelva
queue-line-more = { $n } más en la cola
queue-line-play = después abriré el juego
queue-line-done = Hecho: { $task }
queue-line-failed = No ha salido: { $n } de { $total }
queue-line-decide = { $n ->
    [1] Una tarea espera tu decisión
   *[other] Esperan tu decisión: { $n }
}
queue-title = Progreso
queue-decide = Tienes que decidir
queue-now = Ahora: { $task }
queue-now-paused = En pausa: { $task }
queue-cancel-rest = Cancelar lo demás
    .tip = Lo que ya está instalado se queda; el resto no lo haré. Puedes deshacerlo en “{ history-title }”.
queue-next = Después
queue-done = Hecho
queue-remove = Quitar de la cola
queue-button-named = { $button }: “{ $task }”
queue-parts = Descargar en partes
queue-pace-finding = Busco el tamaño de las partes que va mejor con esta red.
queue-pace-small = Esta red corta las descargas largas, así que los archivos llegan en partes pequeñas. Es más lento, pero llegan.
queue-pace-few = La red se frena cuando llegan muchas partes a la vez, así que llegan menos juntas. Es más lento, pero llegan.
queue-pace-usual = La red funciona como siempre: las partes son grandes y la velocidad es normal.
queue-undo = Deshacer
queue-space = Espacio en disco
queue-stopped = detenido
queue-stopped-left = detenido, { $n ->
        [one] queda { $n } cambio
       *[other] quedan { $n } cambios
    }
queue-in-game = en “{ $game }”
queue-files-wait = y { $n } { $n ->
    [one] archivo más esperando
   *[other] archivos más esperando
}
queue-steps = Hecho: { $done } de { $total }
queue-old-stay = Hasta que lleguen las versiones nuevas, se quedan las antiguas: el juego funciona como antes.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Instalar de todos modos
    .tip = Los archivos nuevos se ponen aunque traigan este problema. Después todo se puede deshacer.
queue-hint = Puedes instalar más: lo nuevo se pone en la cola. Todo se puede deshacer en “{ history-title }”.
queue-paused-hint = En pausa no se pierde nada: lo descargado se queda y “{ queue-go-on }” sigue desde donde se quedó. Mientras tanto puedes jugar: las versiones viejas siguen ahí.
queue-in-queue = En la cola
queue-getting-pct = Descargando, { $pct } %
queue-went = Hecho
queue-not-got = No ha salido
queue-close = Aún no está todo instalado
queue-close-state = Hecho: { $done } de { $total }{ $more ->
    [0] .
   *[other] , y { $more } más en la cola.
}
queue-close-note = Si cierras ahora, lo hecho se queda. Modivi te ofrecerá instalar el resto cuando lo vuelvas a abrir.
queue-close-beside = El juego nuevo aún no está copiado. Si cierras ahora, no aparecerá: luego habrá que instalarlo al lado otra vez. El juego de antes no cambiará.
queue-close-new = La nueva instalación aún no está en el launcher. Si cierras ahora, no aparecerá: habrá que instalar el modpack otra vez.
queue-close-wait = Esperar
queue-close-now = Cerrar ahora
queue-left = La última vez no se instaló todo
queue-left-note = { $n ->
    [one] Queda { $n } cambio
   *[other] Quedan { $n } cambios
}. Puedes instalar el resto ahora.
queue-left-go = Instalar el resto
queue-left-no = No, gracias
queue-left-unmade = La instalación “{ $name }” aún no existe: la última vez Modivi se cerró antes de crearla.
queue-left-make = Instalar
queue-task-in = { $task } (para “{ $game }”)
queue-line-in = { $what } (para “{ $game }”)
queue-line-stopped = Detenido: { $task }
queue-line-server = Detén el servidor y terminaré: { $task }

queue-journal-error = Se aplicaron cambios, pero no se pudo guardar el registro habitual. Comprueba la copia en “{ history-title }”.

queue-line-copying = Copiando el mundo “{ $world }” · { $mb }
queue-line-copying-first = { $task }: copiando “{ $world }” · { $mb }
queue-line-putting = Recuperando el mundo “{ $world }” · { $mb }
queue-copies-first = Empezaré a cambiar el cargador y los mods solo cuando todas las copias estén listas y comprobadas.
queue-pause-copies = Las copias terminadas se guardan; la que está a medias empezará de cero.
queue-copies-beside = El juego de antes no cambia: solo saco copias de él.
queue-pause-beside = Lo ya copiado no se guarda: luego empezaré a copiar de cero.
