# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Kolory mapy
world_layers-colors-blocks = Bloki
    .tip = Świat z góry, jak widać go z wysoka: trawa, woda, piasek, śnieg.
world_layers-colors-time = Gdzie byli gracze
    .tip = Im cieplejszy kolor, tym dłużej byli tu gracze. Szare miejsca: nikt się tam nie zatrzymał.
world_layers-colors-age = Kiedy ostatnio byli tu gracze
    .tip = Tylko miejsca, gdzie byli gracze: jasne niedawno, ciemne dawno (według dnia, w którym gra ostatnio zapisała to miejsce). Tam, gdzie nikt się nie zatrzymał: szaro.
world_layers-colors-size = Miejsce na dysku
    .tip = Ile miejsca na dysku zajmuje każdy chunk. Najjaśniejsze są najcięższe.
world_layers-colors-edges = Niedokończone krawędzie
    .tip = Pomarańczowe chunki gra dopiero zaczęła tworzyć, na krawędzi świata, gdzie ktoś przechodził. Można je usunąć bez strat: gra dokończy je, gdy ktoś tam przyjdzie.
world_layers-colors-biome = Biomy
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = Na mapie
world_layers-layer-marks = Gracze
world_layers-layer-more-marks = Łóżka, śmierci i znaczniki
world_layers-layer-opened = Otwarte skrzynie
    .tip = Skrzynie i beczki, które gracze otworzyli i opróżnili: ślady, że tu byli. Liczba po prawej: w ilu chunkach są.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Widać tylko te na wysokości Y { $y }
world_layers-layer-deep = Podziemne budowle
    .tip = Kopalnie, pradawne miasta, twierdze i inne budowle pod ziemią, linią przerywaną. Gdy mapa jest przecięta, widać tylko budowle na jej wysokości, z tym polem i bez niego.
world_layers-layer-spawners = Przyzywacze potworów
    .tip = Ciemne klatki: miejsca, gdzie pojawiają się potwory. Widać je, gdy mapa jest przybliżona.
world_layers-layer-finds = { world-finds }
world_layers-more = Więcej
    .tip = Rzadziej potrzebne: otwarte skrzynie, podziemne budowle, przyzywacze potworów.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Ukryte w uczciwej grze
# The game's keys, as switches under «Ещё».
world_layers-f3 = Szczegóły przy kursorze (F3)
    .tip = Jak ekran debugowania w grze (F3): współrzędne bloku, chunk, plik regionu i biom przy kursorze.
world_layers-borders = Granice chunków (F3+G)
    .tip = Jak F3+G w grze: siatka chunków i ramki regionów przy każdym przybliżeniu.
world_layers-in-chunks = Liczba po prawej: w ilu chunkach są.
world_layers-closer = Przybliż mapę, żeby je zobaczyć
world_layers-legend-little = Krótko
world_layers-legend-much = Długo
world_layers-legend-nobody = Nikt się tu nie zatrzymał
world_layers-age-nobody = Tu jeszcze nikt nigdzie się nie zatrzymał.
world_layers-legend-edge = Niedokończone chunki
world_layers-recent =
    { $days ->
        [7] Tylko gdzie ktoś był w ostatnim tygodniu
        [30] Tylko gdzie ktoś był w ostatnim miesiącu
        [90] Tylko gdzie ktoś był w ostatnich 3 miesiącach
        [180] Tylko gdzie ktoś był w ostatnim półroczu
        [365] Tylko gdzie ktoś był w ostatnim roku
       *[all] Wszystkie miejsca, gdzie ktoś był
    }
    .tip = Przesuń w lewo, żeby widzieć tylko niedawne miejsca. Reszta zrobi się szara.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }
world_layers-biome-more = I jeszcze { $n } { $n ->
        [one] biom
        [few] biomy
       *[many] biomów
    }
world_layers-biome-less = Pokaż mniej
world_layers-picture = Zapisz mapę jako obrazek (F2)
    .tip = Cała mapa tego wymiaru, w kolorach wybranych teraz, jako obrazek w „Pobranych”.
world_layers-picture-saving = Zapisuję obrazek…
world_layers-picture-saved = Obrazek jest w „Pobranych”: { $file }
world_layers-picture-none = Na razie nie ma tu czego zapisać.
world_layers-picture-failed = Nie udało się zapisać obrazka: { $error }
world_layers-bare = Ukryj wszystko nad mapą (F1)
    .tip = Jak F1 w grze: wszystko nad mapą się chowa, zostaje sama mapa. Powrót: F1, Esc albo przycisk w rogu mapy.

## Under the pointer
world_layers-spawner = Przyzywacz potworów, wysokość { $y }
world_layers-group = { $name } i { $n } { $n ->
        [one] inna budowla
        [few] inne budowle
       *[many] innych budowli
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Inne: { $n }
world_layers-group-zoom = Kliknij, a mapa się przybliży: każda będzie miała swój znak

world_layers-layer-traders = { world_things-group-traders }
    .tip = Osadnicy, którzy handlują, i wędrowni handlarze. Kliknij znaczek, aby zobaczyć oferty.
world_layers-layer-pets = Stworzenia z imieniem i zwierzaki
    .tip = Stworzenia z plakietką i oswojone
