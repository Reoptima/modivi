# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Este mundo está en la carpeta de otro juego. Elige ese juego en Modivi y aquí aparecerán sus copias.

## A copy made now
copies_view-make = Copiar el mundo ahora
# "backups": the folder's own name, as it is.
copies_view-make-where = Una copia es un solo archivo en la carpeta “backups”: el propio juego también guarda ahí las suyas.
copies_view-make-game = El juego está abierto. Ciérralo y podrás copiar el mundo.
# $error: why, a small letter first.
copies_view-make-cannot = No se podrá copiar: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Ocupará hasta { $need }; en el disco hay { $free } libres.
copies_view-make-need = Ocupará hasta { $need }.
copies_view-make-go = Hacer una copia
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = No hay espacio suficiente: hacen falta { $need } y en el disco hay { $free } libres. Libera { $lack } más.

## While it goes. $got, $all: sizes
copies_view-waits = Empezaré cuando termine las otras tareas
copies_view-paused = El trabajo está en pausa
copies_view-paused-note = Empezaré cuando cierres esta ventana y pulses “{ queue-go-on }” arriba.
copies_view-starts = Empezando…
copies_view-waits-game = Cierra el juego y empezaré
copies_view-copying = Copiando el mundo: { $got } de { $all }
copies_view-copying-note = Puedes cerrar esta ventana: la copia se terminará sola. No abras el juego todavía, o la copia se detendrá.
copies_view-checking = Compruebo que la copia esté completa
copies_view-putting = Recuperando el mundo: { $got } de { $all }
copies_view-putting-note = Puedes cerrar esta ventana: el mundo volverá solo. No abras el juego todavía, o el mundo se quedará como está ahora.

## The copies there are
copies_view-reading = Miro qué copias hay…
# A number stands after it.
copies_view-list = Copias de este mundo
copies_view-none = Todavía ninguna. Las copias hechas en el propio juego también aparecerán aquí.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Hoy, { $time }
        [1] Ayer, { $time }
       *[other] { $when }
    }
copies_view-broken = El archivo está dañado o no se terminó de escribir: no se puede recuperar el mundo desde él
copies_view-folder = Mostrar el archivo de la copia
# For a screen reader: which copy the button is of.
copies_view-folder-name = Mostrar el archivo de la copia: { $when }
copies_view-back = Recuperar…
copies_view-back-name = Recuperar el mundo desde la copia: { $when }
copies_view-drop = Borrar la copia
copies_view-drop-name = Borrar la copia: { $when }
copies_view-note = Para borrar varias copias a la vez, también de otros mundos, usa la lista de todas las copias.
    .link = Abrir la lista

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = ¿Recuperar el mundo “{ $world }” desde la copia?
copies_view-ask-now = Ahora
copies_view-ask-then = Después
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Jugaste hoy a las { $time }
        [1] Jugaste ayer a las { $time }
       *[other] Jugaste el { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Como hoy a las { $time }
        [1] Como ayer a las { $time }
       *[other] Como el { $when }
    }
copies_view-ask-lost = Todo lo hecho en el mundo después del { $when } desaparecerá de él: construcciones nuevas, objetos, terreno explorado.
copies_view-ask-same = El mundo no ha cambiado desde entonces: ahora está igual que en la copia.
copies_view-ask-backup = El mundo actual va entero a la copia de seguridad de Modivi. Si cambias de idea, recupéralo en “{ history-title }”.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = El mundo no está en el juego
copies_view-ask-appears = El mundo volverá a aparecer en la lista de mundos del juego. Si cambias de idea, deshazlo en “{ history-title }”.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = La copia es de Minecraft { $mc } y el juego ahora es { $now }. Abre este mundo en { $mc }: una versión más antigua lo abrirá con pérdidas o no lo abrirá.
copies_view-ask-older = La copia es de Minecraft { $mc } y el juego ahora es { $now }. Cuando abras el mundo, el juego lo convertirá para { $now }. La copia no cambiará.
copies_view-ask-stays = La copia se queda en su sitio y se puede usar otra vez.
copies_view-ask-room = Hacen falta { $need } en el disco, hay { $free } libres.
copies_view-ask-close = Antes, cierra el juego.
copies_view-ask-go = Recuperar el mundo
