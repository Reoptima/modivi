# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portale
    .tip = Portale do Netheru i z powrotem. Liczba po prawej mówi, ile ich jest. Kliknij portal na mapie, aby zobaczyć, dokąd prowadzi.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portal do Netheru
        [overworld] Portal na Nadziemie
       *[other] Netherowy portal
    }
world_portal-looking = Sprawdzam, dokąd prowadzi portal…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Para w Netherze: około x { $x }, z { $z }
       *[overworld] Para na Nadziemiu: około x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Jest tam już portal: x { $x }, z { $z }. Gra zaprowadzi cię do niego
world_portal-none = W pobliżu nie ma portalu: gra zbuduje nowy
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] W Netherze jeszcze nikt nie był. Gdy wejdziesz do tego portalu, gra zbuduje parę około x { $x }, z { $z }
       *[overworld] Na Nadziemiu jeszcze nikt nie był. Gdy wejdziesz do tego portalu, gra zbuduje parę około x { $x }, z { $z }
    }
world_portal-show = Pokaż
    .tip = { $to ->
        [nether] Otwórz Nether w tym miejscu
       *[overworld] Otwórz Nadziemie w tym miejscu
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] W Netherze to miejsce jest około x { $x }, z { $z }
       *[overworld] Na Nadziemiu to miejsce jest około x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Tu prowadzi portal z Nadziemia
       *[nether] Tu prowadzi portal z Netheru
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Tu gra szuka portalu: { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    } w każdą stronę
world_portal-taken = Gra zaprowadzi cię do tego portalu

## More of a portal in a chunk's card
world_portal-gone = Tu nie ma już portalu: zniszczono go po tym, jak Modivi odczytał mapę.
world_portal-one = Portal przy x { $x }, y { $y }, z { $z }
world_portal-unseen = Gra nie widzi tego portalu: nie ma go w zapisach świata. Tak bywa, gdy świat zmieniały programy. Zgaś go i zapal ponownie, a gra go zobaczy.
world_portal-either = Są tam dwa portale w tej samej odległości: gra weźmie którykolwiek z nich
world_portal-depends = To zależy od tego, gdzie staniesz w portalu:
world_portal-way = { $end ->
        [west] przy zachodnim brzegu:
        [east] przy wschodnim brzegu:
        [north] przy północnym brzegu:
        [south] przy południowym brzegu:
       *[some] w jednej części:
    } { $what ->
        [place] do portalu w tym miejscu
        [own] do twojego nowego portalu
        [portal] do portalu przy x { $x }, y { $y }, z { $z }
        [either] do jednego z dwóch równie bliskich portali przy x { $x }, y { $y }, z { $z }
       *[new] gra zbuduje nowy przy x { $x }, z { $z }
    }
world_portal-mine = Do zniszczenia
world_portal-mine-place = Twój portal
world_portal-mine-new = Twój nowy portal

## «Где строить портал», the planner
world_portal-plan = Gdzie zbudować portal
    .tip = Pokazuje, gdzie zbudować portal, żeby prowadził tam i z powrotem, jako jedna para
world_portal-plan-off = Portale do Netheru łączą tylko Nadziemie i Nether: Endu ani wymiarów z modów Modivi nie liczy
world_portal-done = Gotowe
    .tip = Zamknij „{ world_portal-plan }” (Esc)
world_portal-at = { $side ->
        [nether] Portal w Netherze
       *[overworld] Portal na Nadziemiu
    }
world_portal-field = { $of ->
        [own] Twój nowy portal, { $k }
       *[place] Miejsce, { $k }
    }
world_portal-field-y = Wysokość stóp w portalu (dolny rząd otworu), jak Y na ekranie F3
world_portal-copy = Kopiuj
world_portal-copied = Skopiowano
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Albo wybierz portal
world_portal-pick-row = x { $x }, z { $z }: { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }
world_portal-ready = Gotowy portal { $w } × { $h }, wzdłuż { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Od gracza: { $nether } { $nether ->
                [one] blok
                [few] bloki
               *[many] bloków
            } przez Nether; na Nadziemiu to { $walk }
           *[spawn] Od punktu odrodzenia: { $nether } { $nether ->
                [one] blok
                [few] bloki
               *[many] bloków
            } przez Nether; na Nadziemiu to { $walk }
        }
       *[overworld] { $from ->
            [player] Od gracza: { $walk } { $walk ->
                [one] blok
                [few] bloki
               *[many] bloków
            } pieszo albo około { $nether } przez Nether
           *[spawn] Od punktu odrodzenia: { $walk } { $walk ->
                [one] blok
                [few] bloki
               *[many] bloków
            } pieszo albo około { $nether } przez Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] W Netherze
       *[overworld] Na Nadziemiu
    }
world_portal-build = Zbuduj portal tutaj: x { $x }, y { $y }, z { $z }
world_portal-square = [Gdzie gra szuka](term-portal-search): kwadrat { $n } × { $n } wokół tego punktu, na dowolnej wysokości
world_portal-empty = Nie ma tu portali: gra zbuduje nowy obok punktu
world_portal-row = Portal przy x { $x }, y { $y }, z { $z }: { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    } { $to ->
        [place] od miejsca
       *[point] od punktu
    }{ $taken ->
        [yes] , gra go weźmie
       *[no] {""}
    }
world_portal-break = Zniszczę
    .tip = Liczy tak, jakby tego portalu nie było, i mówi, jak go usunąć
world_portal-own = Zbuduję tu własny
    .tip = Dodaje do planu nowy portal 2 × 3 w ramie 4 × 5 przy tym punkcie. Przesuń go polami albo przyciskiem „{ world_portal-own-elsewhere }”.
world_portal-along = Wzdłuż { $axis }
world_portal-floor-fair = Nikt tam jeszcze nie był: w uczciwej grze Modivi nie pokazuje, jaka tam jest podłoga
world_portal-floor-here = Stoi na podłodze: Y { $y }
world_portal-floor = Podłoga obok: Y { $y }, { $n } { $way ->
        [higher] wyżej
       *[lower] niżej
    } niż punkt
world_portal-floor-set = Postaw na podłodze
world_portal-floor-none = Przy punkcie nie ma podłogi
world_portal-lava = Pod tym miejscem jest lawa
world_portal-show-there = { $side ->
        [nether] Pokaż w Netherze
       *[overworld] Pokaż na Nadziemiu
    }
world_portal-show-place = Pokaż miejsce
world_portal-failed = Nie udało się odczytać świata: spróbuję jeszcze raz
world_portal-to-there = Tam: { $what ->
        [place] do portalu w tym miejscu
        [own] do twojego nowego portalu
        [portal] do portalu przy x { $x }, y { $y }, z { $z }
        [either] do jednego z dwóch równie bliskich portali przy x { $x }, y { $y }, z { $z }
       *[new] gra zbuduje nowy przy x { $x }, z { $z }
    }
world_portal-to-there-depends = Tam: to zależy od tego, gdzie staniesz w portalu
world_portal-back-from = Z portalu przy x { $x }, y { $y }, z { $z }:
world_portal-back = Z powrotem: { $what ->
        [place] tutaj, para się zgadza
        [own] do twojego nowego portalu: to [portal w jedną stronę](term-portal-one-way)
        [portal] do portalu przy x { $x }, y { $y }, z { $z }: to [portal w jedną stronę](term-portal-one-way)
        [either] do jednego z dwóch równie bliskich portali przy x { $x }, y { $y }, z { $z }: to może być [portal w jedną stronę](term-portal-one-way)
       *[new] gra zbuduje nowy przy x { $x }, z { $z }: to [portal w jedną stronę](term-portal-one-way)
    }
world_portal-back-depends = Z powrotem: to zależy od tego, gdzie staniesz w portalu
world_portal-pair-ok = Para się zgadza
world_portal-fix-build = Żeby para się zgadzała, zbuduj swój portal dokładnie przy x { $x }, y { $y }, z { $z }
world_portal-fix-break = Żeby para się zgadzała, zniszcz portal { $side ->
        [nether] w Netherze
       *[overworld] na Nadziemiu
    } przy x { $x }, y { $y }, z { $z }
world_portal-fix-none = Jednym krokiem pary się nie da zrobić: spróbuj innego miejsca albo zniszcz portale w pobliżu
world_portal-changes = Co jeszcze się zmieni:
world_portal-change = { $side ->
        [nether] Portal w Netherze
       *[overworld] Portal na Nadziemiu
    } przy x { $x }, z { $z } będzie prowadził { $will ->
        [place] do portalu w tym miejscu
        [own] do twojego nowego portalu
        [portal] do portalu przy x { $wx }, z { $wz }
        [new] do nowego portalu, który zbuduje gra
       *[some] w różne miejsca, zależnie od tego, gdzie staniesz
    }, a nie { $was ->
        [place] do portalu w tym miejscu
        [own] do twojego nowego portalu
        [portal] do portalu przy x { $ox }, z { $oz }
        [new] do nowego portalu, który zbudowałaby gra
       *[some] w różne miejsca
    }
world_portal-note = Zniszczyć portal { $side ->
        [nether] w Netherze
       *[overworld] na Nadziemiu
    } przy x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] Teraz prowadzi do niego portal przy x { $px }, z { $pz }
        [here] { $n } { $n ->
            [one] blok
            [few] bloki
           *[many] bloków
        } od miejsca
       *[near] { $n } { $n ->
            [one] blok
            [few] bloki
           *[many] bloków
        } od punktu, do którego zaprowadzi twój portal
    }
world_portal-note-take = Weź krzesiwo albo ognistą kulę i 10 bloków obsydianu. Jeśli zniszczysz portal po tamtej stronie, nie będzie drogi powrotnej, dopóki nie zapalisz nowego.
world_portal-note-pick = Najszybciej ramę niszczy diamentowy albo netherytowy kilof — około 9 sekund na blok; żelazny kilof potrzebuje około 40 sekund, a gołe ręce około 4 minut. Zniszcz dowolny blok ramy oprócz narożnika.
world_portal-note-order = Najpierw zbuduj i zapal swój portal, potem zniszcz ten: wtedy droga powrotna jest zawsze.
world_portal-saved = Wszystko jest tak jak przy ostatnim zapisie świata. Liczą się tylko Nadziemie i Nether: Endu ani wymiarów z modów Modivi nie liczy.
world_portal-live = Gra jest otwarta: zapisuje świat co 5 minut, a w trybie jednoosobowym także w pauzie (Esc). Portal, który właśnie zapaliłeś lub zniszczyłeś, Modivi zobaczy po zapisie.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Jeden portal
world_portal-mode-road = Droga przez Nether
    .tip = Dwa miejsca na Nadziemiu i droga między nimi przez Nether: gdzie zbudować portale, ile iść i w którą stronę
world_portal-route-end = { $n ->
        [1] Skąd
       *[other] Dokąd
    }
world_portal-route-at = { $built ->
        [yes] portal przy x { $x }, y { $y }, z { $z }
       *[no] nowy portal przy x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Więcej
    .tip = Otwórz to miejsce w „{ world_portal-mode-one }”: portale w pobliżu, „{ world_portal-break }”, podłoga, co zabrać
world_portal-route-of = Miejsce { $n } drogi przez Nether
world_portal-route-pair = { $how ->
        [ok] Para się zgadza: w Netherze — przy x { $x }, y { $y }, z { $z }
        [own] Para się zgadza: w Netherze — twój nowy portal przy x { $x }, y { $y }, z { $z }
        [new] W Netherze nie ma jeszcze portalu: gra zbuduje nowy do 16 bloków od x { $x }, y { $y }, z { $z }. Gdzie dokładnie, nie da się powiedzieć z góry
        [cross] Para się nie zgadza: w Netherze gra zaprowadzi do portalu miejsca { $other } przy x { $x }, y { $y }, z { $z }
        [cross-back] Para się nie zgadza: z powrotem gra wyprowadzi do miejsca { $other }
        [back] Para się nie zgadza: z powrotem gra wyprowadzi do portalu przy x { $x }, y { $y }, z { $z } — to [portal w jedną stronę](term-portal-one-way)
        [back-new] Para się nie zgadza: z powrotem gra zbuduje nowy portal przy x { $x }, z { $z } — to [portal w jedną stronę](term-portal-one-way)
        [either] W Netherze — jeden z dwóch równie bliskich portali przy x { $x }, y { $y }, z { $z }: który weźmie gra, nie da się powiedzieć z góry
       *[depends] Dokąd zaprowadzi portal, zależy od tego, gdzie w nim staniesz — zobacz „{ world_portal-route-details }”
    }
world_portal-route-passed = { $far ->
        [yes] Gra nie znajdzie twojego nowego portalu: jest dalej niż 16 bloków od punktu x { $x }, z { $z }
       *[no] Gra nie weźmie twojego nowego portalu: portal przy x { $x }, y { $y }, z { $z } jest bliżej punktu
    }
world_portal-route-cross = Końce się pomieszają: kwadraty, w których gra szuka portali miejsc 1 i 2 w Netherze, nachodzą na siebie.
world_portal-route-fragile = Kwadraty szukania miejsc 1 i 2 w Netherze nachodzą na siebie. Dopóki stoi portal miejsca { $n } w Netherze, pary się zgadzają. Jeśli go zniszczysz, miejsce { $n } zaprowadzi do portalu miejsca { $other }.
world_portal-route-edge = { $way ->
        [there] Punkt miejsca { $n } w Netherze opiera się o granicę świata: gra przysunie go do krawędzi.
       *[back] Droga powrotna miejsca { $n } opiera się o granicę świata: gra przysunie punkt do krawędzi i para może się nie zgadzać.
    }
world_portal-route-title = Droga w Netherze
world_portal-route-straight = Prosto — { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    } na { $dir ->
        [n] północ
        [ne] północny wschód
        [e] wschód
        [se] południowy wschód
        [s] południe
        [sw] południowy zachód
        [w] zachód
       *[nw] północny zachód
    }
    .tip = Obróć się tak, żeby na ekranie F3 w wierszu Facing pierwsza liczba wynosiła około { $yaw }. Z powrotem — około { $back }.
world_portal-route-height = { $way ->
        [up] W górę o { $n }
        [down] W dół o { $n }
       *[flat] Płasko
    }: portale w Netherze są na wysokości { $a } i { $b }
world_portal-route-height-unknown = Wysokość drogi poznamy, gdy portale w Netherze się pojawią
world_portal-route-axes = Wzdłuż x i z — { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }: na { $xdir ->
        [e] wschód
       *[w] zachód
    } do x { $x }, potem na { $zdir ->
        [s] południe
       *[n] północ
    } do z { $z }
world_portal-route-compare = Przez Nether { $k } { $k ->
        [one] raz
       *[other] razy
    } krócej: po Nadziemiu prosto { $w } { $w ->
        [one] blok
        [few] bloki
       *[many] bloków
    }
world_portal-route-compare-not = { $way ->
        [little] Przez Nether tylko trochę krócej
       *[not] Przez Nether nie krócej
    }: po Nadziemiu prosto { $w } { $w ->
        [one] blok
        [few] bloki
       *[many] bloków
    }
world_portal-route-run = Biegiem — około { $fast } { $fastm ->
        [yes] { $fast ->
            [one] minuty
           *[other] minut
        }
       *[no] { $fast ->
            [one] sekundy
           *[other] sekund
        }
    } zamiast { $slow } { $slowm ->
        [yes] { $slow ->
            [one] minuty
           *[other] minut
        }
       *[no] { $slow ->
            [one] sekundy
           *[other] sekund
        }
    }
world_portal-route-both = Żeby obie pary na pewno się zgadzały, zbuduj własne portale w Netherze dokładnie w punktach.
world_portal-route-build-both = Zbuduję oba
world_portal-route-over = { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    } po Nadziemiu
world_portal-route-overlap = Kwadraty nachodzą na siebie
world_portal-route-ok = Obie pary się zgadzają
world_portal-route-bad = Miejsce { $n }: para się nie zgadza

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Postaw miejsce 1: skąd wyruszasz
           *[other] Postaw miejsce 2: dokąd idziesz
        }
        [point-again] { $n ->
            [1] Przestaw miejsce 1: skąd wyruszasz
           *[other] Przestaw miejsce 2: dokąd idziesz
        }
        [place] Postaw miejsce portalu
        [place-again] Przestaw miejsce portalu
        [own] { $side ->
            [nether] Postaw własny portal w Netherze
           *[overworld] Postaw własny portal na Nadziemiu
        }
       *[point-own] Postaw własny portal miejsca { $n } w Netherze
    }
world_portal-put-how = { $how ->
        [map] Kliknij mapę albo portal.
        [keys] Strzałki przesuwają mapę, Enter stawia w krzyżyku pośrodku.
        [square] Kliknij wewnątrz kwadratu: tam gra go znajdzie.
        [block] Kliknij blok.
        [aim] Wyceluj krzyżykiem w blok i kliknij albo naciśnij Enter.
       *[catch] Kliknij widok, aby rozglądać się myszą. Potem wyceluj krzyżykiem w blok i kliknij. Albo od razu Enter — w blok pośrodku.
    } { $esc ->
        [mouse] Esc puszcza mysz.
        [again] Esc zostawia jak było.
       *[off] Esc anuluje.
    }
world_portal-put-elsewhere = { $what ->
        [point] Miejsca drogi stawia się na Nadziemiu.
        [place] { $side ->
            [nether] To miejsce jest w Netherze.
           *[overworld] To miejsce jest na Nadziemiu.
        }
       *[own] { $side ->
            [nether] Własny portal stawia się w Netherze.
           *[overworld] Własny portal stawia się na Nadziemiu.
        }
    }
world_portal-put-here = { $at ->
        [portal] Tutaj: portal przy x { $x }, y { $y }, z { $z }
        [gem] Tutaj: portal w chunku przy x { $x }, z { $z }
        [solid] Tutaj: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Tutaj: x { $x }, y { $y }, z { $z }
       *[block] Tutaj: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Zostało jak było
       *[no] Nic nie postawiono
    }
world_portal-again = Przestaw
world_portal-put-start = Postaw
world_portal-player = Przy graczu
    .tip = Tam, gdzie gracz był przy ostatnim zapisie świata
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Według współrzędnych
world_portal-typed = Współrzędna { $k }
world_portal-own-elsewhere = Postawię gdzie indziej
world_portal-own-at-point = W punkcie x { $x }, z { $z }
world_portal-place-word = Miejsce portalu
world_portal-route-state = { $state ->
        [put] stawiam
        [again] przestawiam
        [wait] postawisz po miejscu { $n }
       *[none] niepostawione
    }
world_portal-route-later = Droga pojawi się, gdy oba miejsca będą postawione.
world_portal-route-own = Własny portal w Netherze · stawiam
world_portal-route-badge = { $n ->
        [1] Miejsce 1, skąd wyruszasz. Kliknij, aby przestawić.
       *[other] Miejsce 2, dokąd idziesz. Kliknij, aby przestawić.
    }
world_portal-route-click = Przestawić miejsce — „{ world_portal-again }” w karcie albo kliknięcie jego znaku na mapie. Karty chunków wrócą, gdy naciśniesz „{ world_portal-done }”.
world_portal-click = Miejsce albo własny portal przestawisz przyciskami w karcie. Karty chunków wrócą, gdy naciśniesz „{ world_portal-done }”.
