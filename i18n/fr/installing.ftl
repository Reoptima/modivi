# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = Installer « { $name } » ?
# The button when something is updated too.
installing-and-update = Installer et mettre à jour
# The check is switched off, or did not work out.
installing-unchecked = Je n’ai pas vérifié si cela marche avec tes mods, ni ce qui s’installe avec.
# $list: a mod and why, several joined.
installing-lost = Impossible à installer : { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = empêche d’installer { $names }
# The button under it. $name: the mod in the way.
installing-off = Désactiver { $name } et installer
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Je cherche une version qui n’oblige à rien changer…
# Under that version's name, small.
installing-other = convient à tes mods : rien à mettre à jour ni à désactiver
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] sortie le { $date }
       *[other] sortie le { $date } { $year }
    }
installing-other-take = Prendre cette version
# $n: how many versions were looked at.
installing-other-none = J’ai aussi regardé d’autres versions du mod ({ $n }) : aucune ne convient si tout reste tel quel.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Cette version a été choisie pour ne pas changer tes mods.
installing-other-back = Revenir à la version précédente
