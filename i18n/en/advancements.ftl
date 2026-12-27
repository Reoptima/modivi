# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Black
        [cat-black] Tuxedo
        [cat-british_shorthair] British Shorthair
        [cat-calico] Calico
        [cat-jellie] Jellie
        [cat-persian] Persian
        [cat-ragdoll] Ragdoll
        [cat-red] Red
        [cat-siamese] Siamese
        [cat-tabby] Tabby
        [cat-white] White
        [wolf-ashen] Ashen
        [wolf-black] Black
        [wolf-chestnut] Chestnut
        [wolf-pale] Pale
        [wolf-rusty] Rusty
        [wolf-snowy] Snowy
        [wolf-spotted] Spotted
        [wolf-striped] Striped
        [wolf-woods] Woods
        [frog-cold] Cold
        [frog-temperate] Temperate
        [frog-warm] Warm
       *[other] { $name }
    }

## The tab

advancements-reading = Reading the advancements of the game and mods…
advancements-lost = The game's file was not found, and the names and conditions of advancements are in it. Start the game once and open the world again.
advancements-old = This version of the game has no such advancements yet: they appeared in version 1.12.
advancements-empty = This game has no advancements with a name.
advancements-page-left = What is left
advancements-page-days = History
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = World recap…
    .tip = A picture to keep or to show to friends: a view of this world, numbers and advancements.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Whose advancements: { $name }
advancements-you = this is you
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Other players

## The tiles and the lists

advancements-all = All together
advancements-of = { $n } of { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = { $n } more { $n ->
        [one] mod
       *[other] mods
    }
advancements-rest = { $n } more
advancements-nearly = Almost done
advancements-nearly-none = Nothing has been started yet. Choose the game or a mod above to see everything there is to achieve.
advancements-hidden = Hidden advancements: { $n }. The game shows them once they are made.
advancements-unknown = { $n } more { $n ->
        [one] advancement is made, but its name is
       *[other] advancements are made, but their names are
    } not here: probably { $n ->
        [one] it comes from a mod that is
       *[other] they come from mods that are
    } not in the game now.

## One advancement

advancements-done = made
advancements-done-on = made on { $date }
advancements-date = { $date }, { $year }
advancements-not-yet = not yet
advancements-left = { $n } left
advancements-found = { $n } of { $all } done
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Missing: { $names }
advancements-lacking = What is missing
advancements-any = Any of these will do
advancements-or = { $a } or { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } or any of { $n } others
advancements-show = Show
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] still to eat
        [beat] still to defeat
        [breed] still to breed
        [tame] still to tame
        [get] still to get
        [make] still to make
        [put] still to place
       *[visit] still to visit
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] block
       *[other] blocks
    } { $dir ->
        [n] north
        [ne] north-east
        [e] east
        [se] south-east
        [s] south
        [sw] south-west
        [w] west
       *[nw] north-west
    }
advancements-land-here = right here
advancements-land-seen = is on the explored land
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = not on the explored land
advancements-land-under = underground, not seen on the map
advancements-land-looking = looking on the map…
advancements-fair = Fair play is on: only places where players have been are searched.

## The days

advancements-days-none = The days when advancements were made will appear here.
advancements-day = { $n } { $n ->
        [one] advancement
       *[other] advancements
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] January
        [2] February
        [3] March
        [4] April
        [5] May
        [6] June
        [7] July
        [8] August
        [9] September
        [10] October
        [11] November
       *[12] December
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] Monday
        [2] Tuesday
        [3] Wednesday
        [4] Thursday
        [5] Friday
        [6] Saturday
       *[7] Sunday
    }
