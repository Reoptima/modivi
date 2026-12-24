# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = Install “{ $name }”?
# The button when something is updated too.
installing-and-update = Install and update
# The check is switched off, or did not work out.
installing-unchecked = I didn't check whether this works with your mods or what else goes in with it.
# $list: a mod and why, several joined.
installing-lost = Can't be installed: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = in the way of { $names }
# The button under it. $name: the mod in the way.
installing-off = Turn off { $name } and install
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Looking for a version that needs nothing changed…
# Under that version's name, small.
installing-other = fits your mods: nothing has to be updated or turned off
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] released { $date }
       *[other] released { $date }, { $year }
    }
installing-other-take = Take this version
# $n: how many versions were looked at.
installing-other-none = I also looked at other versions of the mod ({ $n }): none goes in with everything left as it is.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = This version was taken so that your mods stay as they are.
installing-other-back = Back to the previous version
