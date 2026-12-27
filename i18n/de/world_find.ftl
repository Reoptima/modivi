# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Suchen: Gegenstand, Kreatur, Bauwerk, x z
# Over the list while nothing is typed.
world_find-tip = Schreib, was du suchst, oder einen Ort: 120 −340
world_find-none = Nichts gefunden
    .text = Versuch ein anderes Wort oder einen Ort: 120 −340
world_find-reading = Die Welt wird noch gelesen: Es kommt noch mehr dazu
# The first line when a place is typed.
world_find-go = Gehe zu x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] Chunk
       *[other] Chunks
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Blöcke
world_find-blocks-all = in der ganzen Welt
world_find-blocks-twin = Zusammen mit „{ $name }“
world_find-blocks-tip = Einen Block in der ganzen Welt suchen: Modivi liest alle Chunks dieser Dimension, die das Spiel schon erzeugt hat, und zeigt auf der Karte, wo er liegt.
world_find-blocks-more = Noch { $n }: gib ein genaueres Wort ein
world_find-blocks-fair = Im Fair Play werden Blöcke nicht in der ganzen Welt gesucht
    .tip = Fair Play zeigt nur, was die Spieler selbst sehen konnten. Ausschalten mit dem Knopf „Fair Play“ auf der Karte.

world_find-blocks-stop = { common-stop }
    .tip = Was gefunden wurde, bleibt auf der Karte
world_find-blocks-tick = Auswählen, um zusammen mit anderen zu suchen ({ $keys })
world_find-blocks-hint = – mit Häkchen ({ $keys }) suchst du gleich mehrere
world_find-blocks-find = Ausgewählte suchen ({ $n })
    .tip = Die ausgewählten Blöcke in der ganzen Welt suchen: die Orte aller in einer Liste, die nächsten zuerst
world_find-blocks-most = Mehr als { $n } auf einmal geht nicht
world_find-said-block = { $name }, { $on ->
        [yes] mit Häkchen
       *[other] ohne Häkchen
    }. Ausgewählt: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Angezeigt: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
# German "nächste" means both nearest and next: "Am nächsten" and "Weiter" keep them apart.
world_find-nearest = { $what ->
        [biome] Am nächsten
        [place] Am nächsten
        [spawner] Am nächsten
       *[other] Am nächsten
    }
    .tip = { $player ->
        [yes] Am nächsten beim Spieler
       *[other] Am nächsten zur Kartenmitte
    }
world_find-back = Voriger Ort
    .tip = { $player ->
        [yes] Etwas näher am Spieler
       *[other] Etwas näher
    }
world_find-next = Nächster Ort
    .tip = { $player ->
        [yes] Etwas weiter vom Spieler weg
       *[other] Etwas weiter weg
    }
world_find-at = { $k } von { $n }
world_find-said = { $what } – { $k } von { $n }
world_find-round = Das war der entfernteste Ort, wieder der nächste
    .back = Das war der nächste Ort, jetzt der entfernteste
world_find-off = Nicht mehr zeigen

## Structures: their sections by where they come from, their variants
world_find-source-game = Bauwerke des Spiels
# $name: a datapack's name (its folder or file).
world_find-source-pack = Datenpaket „{ $name }“
world_find-source-unknown = Mod oder Datenpaket nicht gefunden
    .tip = Diese Bauwerke sind von einem Mod oder Datenpaket in der Welt geblieben, das nicht mehr im Spielordner ist.
# On hovering a structure whose name is made from its id.
world_find-from-id = Der Mod gibt diesem Bauwerk keinen Namen: Er stammt aus seinem Namen in den Dateien.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Normal
world_find-variant-n = Variante { $n }
world_find-variant-mountain = Berge
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Sommer
        [winter] Winter
        [autumn] Herbst
       *[spring] Frühling
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Klick auf eins: Ich zeige alle auf der Karte

world_find-things-reading = Truhen der Welt werden gelesen: { $n } %
world_find-things-full = Diese Welt hat sehr viele Gegenstände: Hier sind nicht alle
world_find-sells = Verkauft: { $name }
world_find-buys = Gekauft: { $name }
world_find-from = { $many ->
        [one] für { $n } { $n ->
            [one] Smaragd
           *[other] Smaragde
        }
       *[other] ab { $n } { $n ->
            [one] Smaragd
           *[other] Smaragden
        }
    }
world_find-xyz = x { $x }, z { $z }, Höhe { $y }
world_find-away = { $n } { $n ->
        [one] Block
       *[other] Blöcke
    } entfernt
world_find-spot-n = { $n } Stück · { $at }
world_find-spot-price = { $n } { $n ->
        [one] Smaragd
       *[other] Smaragde
    } · { $at }
world_find-then-mobs = Dann bei Kreaturen, die nächsten zuerst
world_find-more-places = { $n ->
        [one] Noch { $n } Ort
       *[other] Noch { $n } Orte
    }
world_find-more-kinds = Und { $n } weitere: Wort genauer eingeben
world_find-ahead = Vorausschauen
    .tip = Was die nächsten Dorfbewohner verkaufen werden, aus dem Startwert der Welt berechnet
world_find-ahead-line = { $work }, { $level }, Nr. { $n } · { $price }

world_find-hidden = Noch { $n } – in anderen Mods
world_find-show-all = Alle zeigen
world_find-at-tip = @ und der Name eines Mods: nur in diesem Mod suchen
world_find-funnel = { suggest-title }
world_find-funnel-of = Nur in einem Mod suchen: { $name }
world_find-ticks = Nur in Mods suchen
    .text = Die Zahl: wie viel im Mod gefunden würde
world_find-only-mods = Nur aus Mod:
world_find-without-mods = Ohne Mods:
world_find-unfilter = Filter entfernen
world_find-unfilter-one = Filter entfernen: { $name }
world_find-no-mod = In dieser Welt gibt es keinen Mod „{ $name }“
world_find-mod-empty = In dieser Welt gibt es nichts aus dem Mod „{ $name }“
