# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Fijar esta versión
care-pin-tip = Así “Actualizar todo” no tocará este archivo, y no tendrá la marca de actualización. Siempre puedes actualizarlo tú.
care-pin-on = Fijado: “Actualizar todo” no lo toca.
care-pin-held = Ya salió la versión { $version }, pero el archivo está fijado, así que no se actualizará solo.
care-pin-update = Actualizar igualmente
care-pin-update-tip = Seguirá fijado, ya en la versión nueva.
care-pin-mark = Fijado: “Actualizar todo” no lo toca
care-pin-mark-held = Fijado. Versión nueva: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = “{ $a }” y “{ $b }” no funcionan juntos: los dos cambian cómo el juego dibuja el mundo. Puede que el juego no arranque o se cierre de golpe.
care-known-shaders = “{ $a }” y “{ $b }” no funcionan juntos: los dos añaden shaders y se estorban. Puede que el juego no arranque o se cierre de golpe.
care-known-replaced = “{ $b }” ya hace todo lo que hacía “{ $a }”, y juntos se estorban.
care-known-fix = Desactivar “{ $name }”

## Abandoned mods
care-stale = “{ $name }” lleva mucho sin actualizarse: el último cambio fue hace más de { $years ->
        [1] un año
       *[other] { $years } años
    }, y en Modrinth no tiene versión para { $mc }. Mientras funcione, todo bien.
care-archived = Sus autores ya no desarrollan “{ $name }”: en Modrinth está archivado. Mientras funcione, todo bien.
care-stale-home = { care-stale } En su página hay mods parecidos.
care-archived-home = { care-archived } En su página hay mods parecidos.
care-similar = Mods parecidos
care-similar-wait = Buscando mods parecidos…
care-similar-none = No apareció ningún mod parecido para tu juego.
care-similar-error = No se pudieron buscar mods parecidos: { $error }
care-similar-tip = Abrir la página de este mod
care-similar-line = { $author } · { $count } { $n ->
        [one] descarga
       *[other] descargas
    } · { $about }
