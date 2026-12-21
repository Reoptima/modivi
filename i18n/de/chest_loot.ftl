# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Nachsehen, was drin ist
    .tip = Modivi berechnet die Beute genauso, wie es das Spiel beim Öffnen tun wird.
chest_loot-fair = Im Fair Play verrät Modivi nicht, was in ungeöffneten Behältern liegt. Fair Play schaltet man mit dem Knopf „Fair Play“ auf der Karte aus.
# Suspicious sand or gravel.
chest_loot-unbrushed = Noch nie ausgegraben.

## What the game will put there
chest_loot-sealed = Noch nicht geöffnet. Beim Öffnen liegt das hier drin.
chest_loot-brushed = Mit dem Pinsel ausgegraben, kommt heraus:
chest_loot-hover = Beim Öffnen liegt darin:
# Under a thing the game will put there.
chest_loot-coming = Erscheint hier, wenn man es öffnet.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Kommt: { $what }
chest_loot-nothing = Beim Öffnen ist es leer.
# The title's tip: $id, a loot table's name.
chest_loot-table = Beutetabelle: { $id }
chest_loot-anyone = Egal, wer es öffnet: ein Spieler, ein Trichter oder eine Explosion.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Ohne Glück berechnet. Hat der Öffnende den Effekt „Glück“, fällt es anders aus.
chest_loot-code = { $n ->
        [one] Die Mod { $mods } kann hier eigene Dinge hinzufügen: Sie fehlen hier, und dann landet der Rest in anderen Plätzen.
       *[other] Die Mods { $mods } können hier eigene Dinge hinzufügen: Sie fehlen hier, und dann landet der Rest in anderen Plätzen.
    }
chest_loot-code-any = { $n ->
        [one] Kann abweichen: { $mods } ändert Beute per Code, und in welchen Behältern, verraten die Dateien nicht.
       *[other] Kann abweichen: { $mods } ändern Beute per Code, und in welchen Behältern, verraten die Dateien nicht.
    }
chest_loot-rule = { $n ->
        [one] Kann abweichen: Die Tabelle hat eine Regel der Mod { $mods }, die Modivi nicht kennt.
       *[other] Kann abweichen: Die Tabelle hat Regeln der Mods { $mods }, die Modivi nicht kennt.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] Die Beutetabelle { $tables } ist für alte Versionen geschrieben: Das Spiel überspringt einen Teil ihrer Regeln, und Modivi rechnet genauso.
       *[other] Die Beutetabellen { $tables } sind für alte Versionen geschrieben: Das Spiel überspringt einen Teil ihrer Regeln, und Modivi rechnet genauso.
    }
chest_loot-items = Kann abweichen: Welche Verzauberungen ein Ding einer Mod bekommt, hängt von seinen Eigenschaften ab, und die stehen nicht in den Dateien.
chest_loot-map = Wohin die Karte führt, entscheidet das Spiel beim Öffnen. Findet es keinen passenden Ort, gibt es keine Karte.
chest_loot-biome = Kann abweichen: Die Tabelle fragt nach dem Biom, und das Biom dieses Orts lässt sich nicht lesen.
chest_loot-opener = Kann abweichen: Was herauskommt, hängt davon ab, wer es öffnet.
chest_loot-world = Kann abweichen: Was herauskommt, hängt von der Welt im Moment des Öffnens ab: von Wetter, Zeit und Bauwerken.
chest_loot-odd = Kann abweichen: Die Tabelle hat eine Regel, die Modivi anders rechnet als das Spiel.
chest_loot-lost = { $n ->
        [one] { $n } weiteres Ding passt nicht hinein: Das Spiel legt es nicht hinein.
       *[other] { $n } weitere Dinge passen nicht hinein: Das Spiel legt sie nicht hinein.
    }
chest_loot-loose = Wie das Spiel das auf die Plätze verteilt, lässt sich vorher nicht sagen: Ein Behälter einer Mod hat seine eigene Zahl an Plätzen.

## What is not known
chest_loot-seed = Was drin ist, lässt sich vorher nicht sagen: Das Spiel wählt es beim Öffnen.
chest_loot-seed-brushed = Was darin steckt, lässt sich vorher nicht sagen: Das Spiel wählt es beim Ausgraben.
chest_loot-version = Für Minecraft { $version } kann Modivi die Beute noch nicht im Voraus berechnen.
# $id, a loot table's name.
chest_loot-missing = Die Beutetabelle { $id } gibt es weder im Spiel noch in den Mods: Wahrscheinlich bleibt es leer.
chest_loot-broken = Die Beutetabelle { $id } konnte Modivi nicht lesen: Was drin ist, lässt sich hier nicht sagen.
# $list, things' names.
chest_loot-could = Kann enthalten: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Noch { $n } ungeöffneter Behälter: nachsehen, was drin ist
       *[other] Noch { $n } ungeöffnete Behälter: nachsehen, was drin ist
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Modivi berechnet, was in { $n } ungeöffneten Behälter liegt …
       *[other] Modivi berechnet, was in { $n } ungeöffneten Behältern liegt …
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, noch nie geöffnet
chest_loot-place-brushed = Verdächtiger Sand oder Kies, noch nie ausgegraben
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Kann abweichen
