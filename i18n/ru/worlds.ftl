# Texts of src/worlds.rs.

# Which worlds, always used right after "в" ("in"), so in the case that word wants: "мире «Остров»",
# "мирах «Остров», «Замок», «Лес» и ещё 3".
# $count: how many worlds; $names: up to three of them, each in quotes, joined; $rest: how many are not named.
worlds-place = { $count ->
        [1] мире { $names }
       *[other] мирах { $names }{ $rest ->
            [0] {""}
           *[other] {" "}и ещё { $rest }
        }
    }
# What a world loses when a mod goes back to the version before. $place: worlds-place; $name: the mod.
worlds-older = В { $place } есть вещи из «{ $name }». Если зайти туда со старой версией мода, то, чего в ней нет, пропадёт навсегда.
