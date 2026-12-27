# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Mostrar las copias
copies_all_view-hide = Plegar
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Las copias de mundos ocupan otros { $size }.
copies_all_view-about = Desde una copia se puede recuperar un mundo si le pasa algo. Marca las que ya no necesites.
copies_all_view-none = Todavía no hay copias de mundos. Puedes hacer una en la ventana del mundo, en la pestaña “{ world-tab-copies }”.
copies_all_view-extra = Seleccionar todas menos las más nuevas
copies_all_view-delete = Borrar las seleccionadas
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } copia
       *[other] { $n } copias
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Todas las copias del mundo “{ $world }”
copies_all_view-tick-copy = Copia del mundo “{ $world }”: { $when }
copies_all_view-folder-name = Mostrar el archivo de la copia del mundo “{ $world }”: { $when }
copies_all_view-back-name = Recuperar el mundo “{ $world }” desde la copia: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = juego
# Marks of a copy.
copies_all_view-newest = la más nueva
copies_all_view-only = la única
copies_all_view-before = antes del cambio a { $mc }
    .tip = Hice esta copia antes de que el juego cambiara a { $mc }. Con ella se puede deshacer el cambio junto con el mundo.
copies_all_view-broken = dañada
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Copia completa y { $n ->
        [one] { $n } añadido
       *[other] { $n } añadidos
    }
copies_all_view-grows = El mod añade las copias nuevas a esta, por eso solo se puede borrar junto con todas las copias anteriores de ese mod.
copies_all_view-sealed = El mod añade las copias nuevas a esta, y al lado hay una copia de ese mod que Modivi no sabe leer. Por eso esta no se puede borrar.
copies_all_view-gone = Estos mundos ya no están en el juego
copies_all_view-gone-text = Las copias son todo lo que queda de ellos.
# $size: "3,1 ГБ".
copies_all_view-rest = Otros { $size } de estas carpetas no son copias de mundos o son copias que Modivi no sabe leer. No los toca.

## The question before copies are deleted for good
copies_all_view-ask = ¿Borrar para siempre { $n ->
        [one] { $n } copia
       *[other] { $n } copias
    } de mundos: { $size }?
copies_all_view-ask-one = ¿Borrar para siempre la copia del mundo “{ $world }”: { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] ¿Borrar para siempre la última copia del mundo “{ $world }”?
       *[other] ¿Borrar para siempre todas las copias del mundo “{ $world }”?
    }
copies_all_view-ask-text = { $n ->
        [1] El mundo no cambiará. Pero una copia borrada no se puede recuperar: no estará en “{ history-title }”.
       *[other] Los mundos no cambiarán. Pero las copias borradas no se pueden recuperar: no estarán en “{ history-title }”.
    }
copies_all_view-ask-only = No hay otras copias de este mundo. Si le pasa algo, no habrá de dónde recuperarlo.
copies_all_view-ask-gone = Este mundo ya no está en el juego
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] La copia del { $when } ({ $size }) es todo lo que queda de él. Si la borras, no habrá de dónde recuperar el mundo.
       *[other] Estas copias ({ $size }) son todo lo que queda de él. Si las borras, no habrá de dónde recuperar el mundo.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] El mundo { $names } ya no está en el juego. Sin sus copias no habrá de dónde recuperarlo.
       *[other] Los mundos { $names } ya no están en el juego. Sin sus copias no habrá de dónde recuperarlos.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = La copia del mundo “{ $world }” ({ $when }) se hizo antes del cambio a { $mc }. Sin ella se podrá recuperar el juego, pero no este mundo.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 seguirá mostrando las copias borradas en su lista dentro del juego, pero no se podrá volver a ellas.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } copia
       *[other] { $n } copias
    }
copies_all_view-ask-newest = Se queda la más nueva: { $days ->
        [0] hoy, { $time }.
        [1] ayer, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = La más nueva de las que quedan: { $days ->
        [0] hoy, { $time }.
        [1] ayer, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = No quedará ninguna copia de este mundo.
