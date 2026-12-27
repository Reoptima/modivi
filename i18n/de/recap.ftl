# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Weltrückblick
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to } { $year }
       *[no] { $from } { $since } – { $to } { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] Fortschritt
       *[other] Fortschritte
    } { $mods ->
        [yes] in Spiel und Mods
       *[no] im Spiel
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minuten in der Welt
           *[hours] Stunden in der Welt
        }
        [way] Zurückgelegt
        [foot] Zu Fuß
        [swum] Geschwommen
        [elytra] Mit Elytren
        [horse] Zu Pferd
        [boat] Im Boot
        [rail] In der Lore
        [mined] Abgebaute Blöcke
        [diamonds] Abgebautes Diamanterz
        [mobs] Besiegte Kreaturen
        [deaths] Tode
        [jumps] Sprünge
        [bred] Gezüchtete Tiere
        [fish] Gefangene Fische
        [trades] Handel mit Dorfbewohnern
       *[slept] Nächte im Bett
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] Minute in der Welt
               *[other] Minuten in der Welt
            }
           *[hours] { $n ->
                [one] Stunde in der Welt
               *[other] Stunden in der Welt
            }
        }
        [way] { $unit ->
            [km] km zurückgelegt
           *[m] m zurückgelegt
        }
        [foot] { $unit ->
            [km] km zu Fuß
           *[m] m zu Fuß
        }
        [swum] { $unit ->
            [km] km geschwommen
           *[m] m geschwommen
        }
        [elytra] { $unit ->
            [km] km mit Elytren
           *[m] m mit Elytren
        }
        [horse] { $unit ->
            [km] km zu Pferd
           *[m] m zu Pferd
        }
        [boat] { $unit ->
            [km] km im Boot
           *[m] m im Boot
        }
        [rail] { $unit ->
            [km] km in der Lore
           *[m] m in der Lore
        }
        [mined] { $n ->
            [one] Block abgebaut
           *[other] Blöcke abgebaut
        }
        [diamonds] { $n ->
            [one] Diamanterz abgebaut
           *[other] Diamanterze abgebaut
        }
        [mobs] { $n ->
            [one] Kreatur besiegt
           *[other] Kreaturen besiegt
        }
        [deaths] { $n ->
            [one] Tod
           *[other] Tode
        }
        [jumps] { $n ->
            [one] Sprung
           *[other] Sprünge
        }
        [bred] { $n ->
            [one] Tier gezüchtet
           *[other] Tiere gezüchtet
        }
        [fish] { $n ->
            [one] Fisch gefangen
           *[other] Fische gefangen
        }
        [trades] Mal mit Dorfbewohnern gehandelt
       *[slept] { $n ->
            [one] Nacht im Bett
           *[other] Nächte im Bett
        }
    }

## The window: what is on the picture

recap-numbers = Zahlen
recap-numbers-none = Das Spiel hat für diesen Spieler noch nichts gezählt. Zahlen gibt es nach den ersten Minuten in der Welt.
recap-feats-none = Dieser Spieler hat noch keine Fortschritte.
# Over the list. $most: no more find room on the picture.
recap-picked = { $n } von { $most } ausgewählt
recap-picked-all = { $most } von { $most } ausgewählt, mehr passt nicht
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Hintergrund
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Zuhause
        [start] Einstiegspunkt
        [loved] Lieblingsort
        [last] Letzter Ort
       *[map] Karte
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] bei deinem Bett
           *[no] beim Bett des Spielers
        }
        [start] wo die Welt beginnt
        [last] { $you ->
            [yes] wo du die Welt verlassen hast
           *[no] wo der Spieler die Welt verlassen hat
        }
        [map-home] von oben, rund ums Zuhause
       *[map] von oben
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] hier warst du am längsten
       *[no] hier wurde am längsten gespielt
    }
recap-own = Selbst aussuchen …
recap-own-about = die Welt öffnen und eine Ansicht finden
recap-shot = Screenshot …
recap-shot-about = im Spiel mit F2 aufgenommen
# The same place from another side.
recap-other = Anderer Blickwinkel
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Sonnenaufgang
        [day] Tag
        [dusk] Sonnenuntergang
       *[night] Nacht
    }
# For a screen reader: the button above.
recap-hour-is = Tageszeit: { $hour }
recap-looking = Schöne Ansicht wird gesucht …
recap-drawing = Ansicht wird gezeichnet …
recap-no-3d = Die Grafikkarte kann diese Welt nicht in 3D zeichnen. Als Hintergrund gehen die Karte oder ein Screenshot.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Dieser Screenshot ließ sich nicht öffnen: { $error }
recap-shot-kind = es ist kein PNG- oder JPG-Bild
recap-shot-big = das Bild ist zu groß
# The title of the system's window that picks a file.
recap-shot-pick = Screenshot

## Finding a view oneself, in the world's 3D map

recap-own-hint = Such eine Ansicht, die dir gefällt. Auf das Bild kommt, was im Rahmen ist.
recap-own-take = Diese Ansicht nehmen
recap-own-leave = Zurück ohne Auswahl

## Done with it

recap-copy = Kopieren
recap-copied = Das Bild ist kopiert: Du kannst es in einen Chat einfügen.
recap-save = Bild speichern
# $file: the picture's name.
recap-saved = Das Bild ist in „Downloads“: { $file }
recap-save-failed = Das Bild ließ sich nicht speichern: { $error }
recap-show = Im Ordner zeigen
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Bild. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Weltrückblick
