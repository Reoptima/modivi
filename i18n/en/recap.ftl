# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = World recap
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to }, { $year }
       *[no] { $from }, { $since } – { $to }, { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] advancement
       *[other] advancements
    } { $mods ->
        [yes] in game and mods
       *[no] in the game
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minutes in the world
           *[hours] Hours in the world
        }
        [way] Traveled
        [foot] On foot
        [swum] Swimming
        [elytra] By elytra
        [horse] On horseback
        [boat] By boat
        [rail] By minecart
        [mined] Blocks mined
        [diamonds] Diamond ore mined
        [mobs] Mobs defeated
        [deaths] Deaths
        [jumps] Jumps
        [bred] Animals bred
        [fish] Fish caught
        [trades] Trades with villagers
       *[slept] Nights in bed
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] minute in the world
               *[other] minutes in the world
            }
           *[hours] { $n ->
                [one] hour in the world
               *[other] hours in the world
            }
        }
        [way] { $unit ->
            [km] km traveled
           *[m] m traveled
        }
        [foot] { $unit ->
            [km] km on foot
           *[m] m on foot
        }
        [swum] { $unit ->
            [km] km swum
           *[m] m swum
        }
        [elytra] { $unit ->
            [km] km by elytra
           *[m] m by elytra
        }
        [horse] { $unit ->
            [km] km on horseback
           *[m] m on horseback
        }
        [boat] { $unit ->
            [km] km by boat
           *[m] m by boat
        }
        [rail] { $unit ->
            [km] km by minecart
           *[m] m by minecart
        }
        [mined] { $n ->
            [one] block mined
           *[other] blocks mined
        }
        [diamonds] { $n ->
            [one] diamond ore mined
           *[other] diamond ores mined
        }
        [mobs] { $n ->
            [one] mob defeated
           *[other] mobs defeated
        }
        [deaths] { $n ->
            [one] death
           *[other] deaths
        }
        [jumps] { $n ->
            [one] jump
           *[other] jumps
        }
        [bred] { $n ->
            [one] animal bred
           *[other] animals bred
        }
        [fish] fish caught
        [trades] { $n ->
            [one] trade with villagers
           *[other] trades with villagers
        }
       *[slept] { $n ->
            [one] night in bed
           *[other] nights in bed
        }
    }

## The window: what is on the picture

recap-numbers = Numbers
recap-numbers-none = The game has not counted anything for this player yet. Numbers will appear after the first minutes in the world.
recap-feats-none = This player has no advancements yet.
# Over the list. $most: no more find room on the picture.
recap-picked = { $n } of { $most } chosen
recap-picked-all = { $most } of { $most } chosen, no more will fit
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Background
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Home
        [start] World spawn
        [loved] Favorite place
        [last] Last place
       *[map] Map
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] by your bed
           *[no] by the player's bed
        }
        [start] where the world begins
        [last] { $you ->
            [yes] where you left the world
           *[no] where the player left the world
        }
        [map-home] from above, around home
       *[map] from above
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] where you stayed longest
       *[no] where most time was spent
    }
recap-own = Choose a view…
recap-own-about = open the world and find one
recap-shot = Screenshot…
recap-shot-about = taken in the game with F2
# The same place from another side.
recap-other = Another angle
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Sunrise
        [day] Day
        [dusk] Sunset
       *[night] Night
    }
# For a screen reader: the button above.
recap-hour-is = Time of day: { $hour }
recap-looking = Looking for a good view…
recap-drawing = Drawing the view…
recap-no-3d = The graphics card cannot draw this world in 3D, so the background can be the map or a screenshot.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = This screenshot could not be opened: { $error }
recap-shot-kind = it is not a PNG or JPG picture
recap-shot-big = the picture is too big
# The title of the system's window that picks a file.
recap-shot-pick = Screenshot

## Finding a view oneself, in the world's 3D map

recap-own-hint = Find a view you like. What is inside the frame will be on the picture.
recap-own-take = Take this view
recap-own-leave = Go back without it

## Done with it

recap-copy = Copy
recap-copied = Picture copied: you can paste it into a chat.
recap-save = Save picture
# $file: the picture's name.
recap-saved = The picture is in “Downloads”: { $file }
recap-save-failed = The picture could not be saved: { $error }
recap-show = Show in folder
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Picture. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = World recap
