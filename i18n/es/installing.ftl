# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = ¿Instalar «{ $name }»?
# The button when something is updated too.
installing-and-update = Instalar y actualizar
# The check is switched off, or did not work out.
installing-unchecked = No comprobé si funciona con tus mods ni qué más se instala con ello.
# $list: a mod and why, several joined.
installing-lost = No se podrá instalar: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = impide instalar { $names }
# The button under it. $name: the mod in the way.
installing-off = Desactivar { $name } e instalar
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Busco una versión con la que no haya que cambiar nada…
# Under that version's name, small.
installing-other = encaja con tus mods: no hay que actualizar ni desactivar nada
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] publicada el { $date }
       *[other] publicada el { $date } de { $year }
    }
installing-other-take = Elegir esta versión
# $n: how many versions were looked at.
installing-other-none = También miré otras versiones del mod ({ $n }): ninguna sirve si todo se queda como está.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Se eligió esta versión para no cambiar tus mods.
installing-other-back = Volver a la versión anterior
