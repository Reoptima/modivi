# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } y { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Lo miré hoy a las { $time }.
        [1] Lo miré ayer a las { $time }.
       *[other] Lo miré el { $when }.
    }
wait-count = { $n ->
        [one] { $n } mod de { $all } está listo.
       *[other] { $n } mods de { $all } están listos.
    }

wait-page = Esperar a los mods
    .about = Marca los mods sin los que no vas a pasar, y en «{ main-nav-home }» verás cuáles ya han salido para la { $version }.
    .go = Esperar la { $version }…
wait-page-next = Esperar la próxima versión
    .about = Cuando salga una versión nueva de Minecraft, en «{ main-nav-home }» verás qué mods están listos para ella.
    .go = Esperar la próxima
wait-page-waiting = Esperando { $n } { $n ->
        [one] mod
       *[other] mods
    }
wait-page-names = { $names }.
wait-who = Elegir mods…
wait-stop = Dejar de esperar

wait-choose = Esperar Minecraft { $version }
    .about = Marca los mods sin los que no vas a pasar. Cuando todos los marcados hayan salido para la { $version }, en «{ main-nav-home }» aparecerá el botón para pasar.
    .ok = Esperar
wait-choose-ready = { $n ->
        [one] { $n } mod de { $all } ya está listo
       *[other] { $n } mods de { $all } ya están listos
    }
wait-choose-list = Aún no están listos
wait-choose-risk = Sin él desaparecerán cosas en { $place }
wait-choose-held = Ya ha salido, pero necesita { $kind ->
        [library] la biblioteca
       *[mod] el mod
    } { $needs }, que aún no
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Ya ha salido, pero aún no funciona junto con { $needs }
wait-choose-stale = Lleva más de un año sin actualizarse, puede que nunca salga
wait-choose-updated = Actualizado { $ago }
wait-choose-not-yet = Aún no tiene versión para ella
wait-choose-libraries = No hace falta marcar las bibliotecas: un mod cuenta como listo cuando también han salido las que necesita.
wait-choose-unknown = { $n ->
        [1] { $names } no es de Modrinth y no puedo saber nada de él. Míralo en la página del autor.
       *[other] { $names } no son de Modrinth y no puedo saber nada de ellos. Míralo en las páginas de sus autores.
    }
wait-choose-net = Mientras esperas, Modivi pregunta una vez al día a Modrinth y a { $loader } qué ha salido.

wait-home = Esperando Minecraft { $version }
wait-home-next = Esperando la próxima versión de Minecraft
    .text = La más nueva ahora es la { $version }, y ya la tienes. Cuando salga la próxima, te mostraré qué mods están listos para ella.
wait-home-ready = Ya han salido para Minecraft { $version } todos los mods que esperabas
wait-home-off = { $n ->
        [1] { $names } aún no ha salido: se desactivará al pasar.
       *[other] { $names } aún no han salido: se desactivarán al pasar.
    }
wait-home-asking = Mirando qué ha salido ya…
wait-home-silent = Todavía no he podido saber qué ha salido. Lo intentaré más tarde.
wait-home-loader = { $loader } aún no ha salido para ella, y sin él los mods no funcionan.
wait-home-newer = Ya ha salido la { $version }, y puede que los mods salgan directamente para ella.
wait-home-held = Solo falta { $name }: ya ha salido, pero { $kind ->
        [library] su biblioteca
       *[mod] el mod que necesita,
    } { $needs }, aún no.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Solo falta { $name }: ya ha salido, pero aún no funciona junto con { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Las versiones nuevas ya han salido, solo falta comprobar los archivos.
wait-home-part = { $n ->
        [1] { $came } ya ha salido.
       *[other] { $came } ya han salido.
    } Aún faltan: { $rest }.
wait-home-names = Aún faltan: { $names }.
wait-home-old = { $site ->
        [none] Así era { $ago }: desde entonces no hay conexión.
       *[other] Así era { $ago }: desde entonces { $site } no responde.
    }
wait-newer = Esperar la { $version }
wait-how = Cómo pasar
wait-absent = Esperando { $n } { $n ->
        [one] mod más
       *[other] mods más
    } para la { $version }
    .about = { $names }. Cuando salgan, podrás ponerlos desde aquí.
wait-put = Ya están para la { $version }: { $names }
    .ok = Instalar
wait-missing = Estos mods no estaban para la { $version } cuando se instaló el juego. Cuando salgan, en “{ main-nav-home }” aparecerá el botón “{ wait-put.ok }”.
wait-missing-out = { $name }: ya ha salido
