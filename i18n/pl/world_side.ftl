# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Ten świat nie ma jeszcze terenu: nikt w nim nie grał.

## Players and marks
world_side-players = Gracze
world_side-player-seen = Ostatnio w grze { $when }
world_side-more = Więcej
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Pokaż na mapie
world_side-player-things = Rzeczy
    .tip = Co gracz ma na sobie, przy sobie i w skrzyni Endu
world_side-player-less = Mniej
world_side-player-mode = { $mode ->
        [0] Tryb przetrwania
        [1] Tryb kreatywny
        [2] Tryb przygodowy
        [3] Tryb widza
       *[other] Tryb gry nieznany
    }
world_side-player-played = W tym świecie: { $time }
world_side-player-went = Droga: { $km } km pieszo, wpław, wierzchem i w locie
world_side-player-mined = Wykopane bloki: { $n }, w tym złoże diamentu: { $diamonds }
world_side-player-fights = Pokonane stworzenia: { $kills }, śmierci: { $deaths }
world_side-player-level = Poziom doświadczenia: { $n }
world_side-marks = Znaczniki

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Ślady graczy
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Otwarte skrzynie: { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }
    .text = Skrzynie i beczki, które ktoś otworzył. To nic cennego, tylko ślad, że byli tu gracze: gra stawia skrzynie zamknięte. Przycinanie je zostawia, dopóki zaznaczone jest „Zostawiaj otwarte skrzynie”.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Bloki od { $x0 }, { $z0 } do { $x1 }, { $z1 }
world_side-chunk-none = Nie ma tu chunka: gra jeszcze go nie stworzyła
world_side-chunk-later = To miejsce jest jeszcze czytane
world_side-chunk-spawners = Przyzywacze potworów: { $n }
world_side-chunk-opened = Otwarta skrzynia lub beczka — ślad graczy
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Pokoloruj mapę: „{ $colors }”
world_side-chunk-copy = Kopiuj współrzędne
    .short = Kopiuj
    .tip = Współrzędne środka tego chunka: x i z. Wklej je, gdzie chcesz ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Skopiowano: { $x } { $z }

## Structures
world_side-structures = Budowle

world_side-traders-chips = Wybierz zawód: pokażę tych handlarzy na liście i na mapie
