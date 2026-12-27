# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Kartenfarben
world_layers-colors-blocks = Blöcke
    .tip = Die Welt von oben, wie aus der Höhe gesehen: Gras, Wasser, Sand, Schnee.
world_layers-colors-time = Wo Spieler waren
    .tip = Je wärmer die Farbe, desto länger waren Spieler hier. Graue Orte: Dort hat sich niemand aufgehalten.
world_layers-colors-age = Wann zuletzt Spieler hier waren
    .tip = Nur Orte, an denen Spieler waren: helle vor Kurzem, dunkle vor langer Zeit (nach dem Tag, an dem das Spiel den Ort zuletzt gespeichert hat). Wo niemand geblieben ist: grau.
world_layers-colors-size = Speicherplatz
    .tip = Wie viel Speicherplatz jeder Chunk braucht. Die hellsten sind die schwersten.
world_layers-colors-edges = Unfertige Ränder
    .tip = Die orangen Chunks hat das Spiel nur angefangen, am Rand der Welt, wo jemand vorbeikam. Sie können weg, ohne dass etwas verloren geht: Das Spiel macht sie fertig, wenn jemand hinkommt.
world_layers-colors-biome = Biome
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = Auf der Karte
world_layers-layer-marks = Spieler
world_layers-layer-more-marks = Betten, Todesorte und Wegpunkte
world_layers-layer-opened = Geöffnete Truhen
    .tip = Truhen und Fässer, die Spieler geöffnet und geleert haben: Spuren, dass sie hier waren. Die Zahl rechts: in wie vielen Chunks es welche gibt.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Nur die auf Höhe Y { $y } sind zu sehen
world_layers-layer-deep = Unterirdische Bauwerke
    .tip = Minen, antike Stätten, Festungen und andere Bauwerke unter dem Land, gestrichelt. Ist die Karte geschnitten, sind nur die Bauwerke auf ihrer Höhe zu sehen, mit oder ohne dieses Häkchen.
world_layers-layer-spawners = Spawner
    .tip = Dunkle Käfige: Orte, an denen Monster erscheinen. Zu sehen, wenn die Karte herangezoomt ist.
world_layers-layer-finds = { world-finds }
world_layers-more = Mehr
    .tip = Seltener gebraucht: geöffnete Truhen, unterirdische Bauwerke, Spawner.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Bei Fair Play verborgen
# The game's keys, as switches under «Ещё».
world_layers-f3 = Details am Zeiger (F3)
    .tip = Wie der Debug-Bildschirm im Spiel (F3): Koordinaten des Blocks, Chunk, Regionsdatei und Biom am Zeiger.
world_layers-borders = Chunkgrenzen (F3+G)
    .tip = Wie F3+G im Spiel: das Chunk-Raster und die Rahmen der Regionen bei jedem Zoom.
world_layers-in-chunks = Die Zahl rechts: in wie vielen Chunks es welche gibt.
world_layers-closer = Zoome näher heran, um sie zu sehen
world_layers-legend-little = Kurz
world_layers-legend-much = Lange
world_layers-legend-nobody = Hier ist niemand geblieben
world_layers-age-nobody = Hier ist bisher nirgends jemand geblieben.
world_layers-legend-edge = Unfertige Chunks
world_layers-recent =
    { $days ->
        [7] Nur wo in der letzten Woche jemand war
        [30] Nur wo im letzten Monat jemand war
        [90] Nur wo in den letzten 3 Monaten jemand war
        [180] Nur wo im letzten halben Jahr jemand war
        [365] Nur wo im letzten Jahr jemand war
       *[all] Alle Orte, an denen jemand war
    }
    .tip = Nach links schieben, um nur Orte zu sehen, an denen kürzlich jemand war. Der Rest wird grau.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] Chunk
       *[other] Chunks
    }
world_layers-biome-more = Und { $n } { $n ->
        [one] weiteres Biom
       *[other] weitere Biome
    }
world_layers-biome-less = Weniger zeigen
world_layers-picture = Karte als Bild speichern (F2)
    .tip = Die ganze Karte dieser Dimension, in den gerade gewählten Farben, als Bild in „Downloads“.
world_layers-picture-saving = Bild wird gespeichert …
world_layers-picture-saved = Das Bild ist in „Downloads“: { $file }
world_layers-picture-none = Hier gibt es noch nichts zu speichern.
world_layers-picture-failed = Das Bild konnte nicht gespeichert werden: { $error }
world_layers-bare = Alles über der Karte ausblenden (F1)
    .tip = Wie F1 im Spiel: Alles über der Karte verschwindet, nur die Karte bleibt. Zurück mit F1, Esc oder dem Knopf in der Ecke der Karte.

## Under the pointer
world_layers-spawner = Spawner, Höhe { $y }
world_layers-group = { $name } und { $n } { $n ->
        [one] weiteres Bauwerk
       *[other] weitere Bauwerke
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Andere: { $n }
world_layers-group-zoom = Klicke, um näher heranzugehen: Dann hat jedes sein eigenes Zeichen

world_layers-layer-traders = { world_things-group-traders }
    .tip = Dorfbewohner, die handeln, und fahrende Händler. Ein Klick auf das Zeichen zeigt die Angebote.
world_layers-layer-pets = Kreaturen mit Namen und Haustiere
    .tip = Kreaturen mit Namensschild und gezähmte
