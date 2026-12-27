# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Znajdź: przedmiot, stworzenie, budowla, x z
# Over the list while nothing is typed.
world_find-tip = Wpisz, co znaleźć, albo miejsce: 120 −340
world_find-none = Nic nie znaleziono
    .text = Spróbuj innego słowa albo miejsca: 120 −340
world_find-reading = Świat jest jeszcze czytany: znajdzie się więcej
# The first line when a place is typed.
world_find-go = Przejdź do x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Bloki
world_find-blocks-all = w całym świecie
world_find-blocks-twin = Razem z „{ $name }”
world_find-blocks-tip = Szukanie bloku w całym świecie: Modivi przeczyta wszystkie chunki tego wymiaru, które gra już stworzyła, i pokaże na mapie, gdzie leży.
world_find-blocks-more = Jeszcze { $n }: wpisz dokładniejsze słowo
world_find-blocks-fair = W uczciwej grze bloki nie są szukane w całym świecie
    .tip = Uczciwa gra pokazuje tylko to, co gracze mogli zobaczyć sami. Wyłącza się ją przyciskiem „Uczciwa gra” na mapie.

world_find-blocks-stop = { common-stop }
    .tip = To, co znaleziono, zostanie na mapie
world_find-blocks-tick = Zaznacz, żeby szukać razem z innymi ({ $keys })
world_find-blocks-hint = — zaznacz pola ({ $keys }), żeby szukać kilku naraz
world_find-blocks-find = Szukaj zaznaczonych ({ $n })
    .tip = Szukaj zaznaczonych bloków w całym świecie: miejsca wszystkich na jednej liście, od najbliższego
world_find-blocks-most = Naraz można szukać najwyżej { $n }
world_find-said-block = { $name }, { $on ->
        [yes] zaznaczony
       *[other] niezaznaczony
    }. Zaznaczono: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Pokazane: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Najbliższe miejsce
        [place] Najbliższe miejsce
        [spawner] Najbliższy
       *[other] Najbliższa
    }
    .tip = { $player ->
        [yes] Najbliżej gracza
       *[other] Najbliżej środka mapy
    }
world_find-back = Poprzednie miejsce
    .tip = { $player ->
        [yes] Trochę bliżej gracza
       *[other] Trochę bliżej
    }
world_find-next = Następne miejsce
    .tip = { $player ->
        [yes] Trochę dalej od gracza
       *[other] Trochę dalej
    }
world_find-at = { $k } z { $n }
world_find-said = { $what } — { $k } z { $n }
world_find-round = To było najdalsze, znowu najbliższe
    .back = To było najbliższe, teraz najdalsze
world_find-off = Przestań pokazywać

## Structures: their sections by where they come from, their variants
world_find-source-game = Budowle gry
# $name: a datapack's name (its folder or file).
world_find-source-pack = Paczka danych „{ $name }”
world_find-source-unknown = Nie znaleziono moda ani paczki danych
    .tip = Te budowle zostały w świecie po modzie lub paczce danych, których nie ma już w folderze gry.
# On hovering a structure whose name is made from its id.
world_find-from-id = Mod nie nadaje tej budowli nazwy: pochodzi ona z jej nazwy w plikach.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Zwykły wygląd
world_find-variant-n = Wariant { $n }
world_find-variant-mountain = Góry
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Lato
        [winter] Zima
        [autumn] Jesień
       *[spring] Wiosna
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Kliknij jedną — pokażę wszystkie takie na mapie

world_find-things-reading = Czytam skrzynie świata: { $n }%
world_find-things-full = W tym świecie jest bardzo dużo przedmiotów: nie ma tu wszystkich
world_find-sells = Sprzedają: { $name }
world_find-buys = Kupują: { $name }
world_find-from = { $many ->
        [one] za { $n } { $n ->
            [one] szmaragd
            [few] szmaragdy
           *[many] szmaragdów
        }
       *[other] od { $n } { $n ->
            [one] szmaragdu
           *[other] szmaragdów
        }
    }
world_find-xyz = x { $x }, z { $z }, wysokość { $y }
world_find-away = w odległości { $n } { $n ->
        [one] bloku
       *[other] bloków
    }
world_find-spot-n = { $n } szt. · { $at }
world_find-spot-price = { $n } { $n ->
        [one] szmaragd
        [few] szmaragdy
       *[many] szmaragdów
    } · { $at }
world_find-then-mobs = Dalej u stworzeń, od najbliższego
world_find-more-places = Jeszcze { $n } { $n ->
        [one] miejsce
        [few] miejsca
       *[many] miejsc
    }
world_find-more-kinds = I jeszcze { $n }: wpisz dokładniejsze słowo
world_find-ahead = Zajrzyj naprzód
    .tip = Co sprzedadzą następni osadnicy: obliczone z ziarna świata
world_find-ahead-line = { $work }, { $level }, { $n }. · { $price }

world_find-hidden = Jeszcze { $n } — w innych modach
world_find-show-all = Pokaż wszystko
world_find-at-tip = Wpisz @ i nazwę moda, aby szukać tylko w nim
world_find-funnel = { suggest-title }
world_find-funnel-of = Szukaj tylko w modzie: { $name }
world_find-ticks = Szukaj tylko w modach
    .text = Liczba: ile znalazłoby się w modzie
world_find-only-mods = Tylko z moda:
world_find-without-mods = Bez moda:
world_find-unfilter = Usuń filtr
world_find-unfilter-one = Usuń filtr: { $name }
world_find-no-mod = W tym świecie nie ma moda „{ $name }”
world_find-mod-empty = W tym świecie nie ma niczego z moda „{ $name }”
