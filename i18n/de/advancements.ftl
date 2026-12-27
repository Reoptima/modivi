# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Schwarz
        [cat-black] Schwarz-weiß
        [cat-british_shorthair] Britisch Kurzhaar
        [cat-calico] Dreifarbig
        [cat-jellie] Jellie
        [cat-persian] Perser
        [cat-ragdoll] Ragdoll
        [cat-red] Rot
        [cat-siamese] Siam
        [cat-tabby] Getigert
        [cat-white] Weiß
        [wolf-ashen] Aschgrau
        [wolf-black] Schwarz
        [wolf-chestnut] Kastanienbraun
        [wolf-pale] Blass
        [wolf-rusty] Rostrot
        [wolf-snowy] Schneeweiß
        [wolf-spotted] Gefleckt
        [wolf-striped] Gestreift
        [wolf-woods] Waldwolf
        [frog-cold] Kalt
        [frog-temperate] Gemäßigt
        [frog-warm] Warm
       *[other] { $name }
    }

## The tab

advancements-reading = Fortschritte des Spiels und der Mods werden gelesen …
advancements-lost = Die Datei des Spiels wurde nicht gefunden, und darin stehen die Namen und Bedingungen der Fortschritte. Starte das Spiel einmal und öffne die Welt noch einmal.
advancements-old = In dieser Version des Spiels gibt es solche Fortschritte noch nicht: Sie kamen mit Version 1.12.
advancements-empty = In diesem Spiel gibt es keinen Fortschritt mit einem Namen.
advancements-page-left = Was noch fehlt
advancements-page-days = Verlauf
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Weltrückblick …
    .tip = Ein Bild als Andenken oder für Freunde: ein Blick auf diese Welt, Zahlen und Fortschritte.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Wessen Fortschritte: { $name }
advancements-you = das bist du
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Andere Spieler

## The tiles and the lists

advancements-all = Insgesamt
advancements-of = { $n } von { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = { $n } { $n ->
        [one] weitere Mod
       *[other] weitere Mods
    }
advancements-rest = { $n } weitere
advancements-nearly = Fast geschafft
advancements-nearly-none = Noch ist nichts angefangen. Wähle oben das Spiel oder einen Mod, um alles zu sehen, was sich erreichen lässt.
advancements-hidden = Versteckte Fortschritte: { $n }. Das Spiel zeigt sie, sobald sie erzielt sind.
advancements-unknown = { $n ->
        [one] Ein weiterer Fortschritt ist erzielt, aber sein Name fehlt
       *[other] { $n } weitere Fortschritte sind erzielt, aber ihre Namen fehlen
    } hier: Wahrscheinlich { $n ->
        [one] stammt er aus einem Mod, der
       *[other] stammen sie aus Mods, die
    } gerade nicht im Spiel { $n ->
        [one] ist
       *[other] sind
    }.

## One advancement

advancements-done = erzielt
advancements-done-on = erzielt am { $date }
advancements-date = { $date } { $year }
advancements-not-yet = noch nicht
advancements-left = noch { $n }
advancements-found = { $n } von { $all } fertig
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Es fehlen: { $names }
advancements-lacking = Was fehlt
advancements-any = Eines davon genügt
advancements-or = { $a } oder { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } oder { $n } andere zur Wahl
advancements-show = Zeigen
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] noch zu essen
        [beat] noch zu besiegen
        [breed] noch zu züchten
        [tame] noch zu zähmen
        [get] noch zu besorgen
        [make] noch herzustellen
        [put] noch zu platzieren
       *[visit] noch zu besuchen
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } nach { $dir ->
        [n] Norden
        [ne] Nordosten
        [e] Osten
        [se] Südosten
        [s] Süden
        [sw] Südwesten
        [w] Westen
       *[nw] Nordwesten
    }
advancements-land-here = ganz in der Nähe
advancements-land-seen = gibt es im erkundeten Gebiet
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = nicht im erkundeten Gebiet
advancements-land-under = unter der Erde, auf der Karte nicht zu sehen
advancements-land-looking = wird auf der Karte gesucht …
advancements-fair = Fair Play ist an: Gesucht wird nur dort, wo Spieler schon waren.

## The days

advancements-days-none = Hier erscheinen die Tage, an denen Fortschritte erzielt wurden.
advancements-day = { $n } { $n ->
        [one] Fortschritt
       *[other] Fortschritte
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] Januar
        [2] Februar
        [3] März
        [4] April
        [5] Mai
        [6] Juni
        [7] Juli
        [8] August
        [9] September
        [10] Oktober
        [11] November
       *[12] Dezember
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] Montag
        [2] Dienstag
        [3] Mittwoch
        [4] Donnerstag
        [5] Freitag
        [6] Samstag
       *[7] Sonntag
    }
