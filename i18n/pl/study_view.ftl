study_view-name = Zbadaj
    .tip = Linijka i ramka: ile bloków dzieli dwa miejsca, co jest w ramce, gdzie jest ruda i co rośnie.
study_view-done = Gotowe
    .tip = Zamknij linijkę i ramkę (Esc)
study_view-ruler = Linijka
study_view-frame = Ramka
study_view-hint = { $mode ->
        [fly] Wyceluj celownik w blok i kliknij albo naciśnij Enter:
       *[orbit] Kliknij blok albo wskaż go i naciśnij Enter:
    } { $what ->
        [ruler] { $step ->
            [second] to będzie drugi punkt linijki.
           *[first] to będzie pierwszy punkt linijki.
        }
       *[frame] { $step ->
            [second] to będzie drugi róg ramki.
           *[first] to będzie pierwszy róg ramki.
        }
    } { $mode ->
        [fly] Esc puszcza mysz, drugi Esc zamyka.
       *[orbit] Esc zamyka.
    }

study_view-said-point = Punkt: x { $x }, y { $y }, z { $z }
study_view-said-frame = Ramka { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Punkt { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Kliknij dwa bloki, a linijka pokaże, ile je dzieli.
study_view-diff = Różnica
study_view-with-ends = Bloków z końcami
study_view-along-x = Po x (wschód–zachód)
study_view-along-y = Po y (wysokość)
study_view-along-z = Po z (południe–północ)
study_view-straight = W linii prostej: { $tenth ->
        [0] { $whole } { $whole ->
            [one] blok
            [few] bloki
           *[many] bloków
        }
       *[other] { $whole },{ $tenth } bloku
    }
study_view-copy-points = Współrzędne
    .tip = Skopiuj współrzędne obu punktów
study_view-go-second = Do drugiego punktu
    .tip = Widok 3D przeniesie się do drugiego punktu.
study_view-reset = Wyczyść
study_view-copied = Skopiowano

study_view-frame-hint = Kliknij dwa bloki: to będą rogi ramki. Policzy się wszystko w środku, także w litej skale.
study_view-frame-second = Teraz kliknij drugi róg.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] pole
        [few] pola
       *[many] pól
    }
study_view-sides = Boki
    .tip = Przesuń każdy bok ramki o dokładną liczbę bloków
study_view-new = Nowa ramka
    .tip = Usuń tę ramkę i postaw inną
study_view-edge = Dalej ramki nie postawisz: tam kończą się wczytane bloki. Przesuń widok albo wybierz większy obszar w „{ world_map-3d-looks }”.
study_view-reading = Liczę, co jest w środku…
study_view-west = Zachód
study_view-east = Wschód
study_view-bottom = Dół
study_view-top = Góra
study_view-north = Północ
study_view-south = Południe
study_view-less = { $side }: o blok mniej
study_view-more = { $side }: o blok więcej
study_view-handle = { $side }: przeciągnij, aby przesunąć ten bok ramki

study_view-tab-blocks = Bloki · { $n }
study_view-tab-things = Przedmioty · { $n }
study_view-tab-ore = Ruda · { $n }
study_view-tab-farm = Farma

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] stos
            [few] stosy
           *[many] stosów
        }
       *[other] { $stacks } { $stacks ->
            [one] stos
            [few] stosy
           *[many] stosów
        } i { $rest }
    }
study_view-copy-list = Skopiuj jako listę
    .tip = Skopiuj listę, by wkleić ją do notatek albo na czat

study_view-total = Razem { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }: { $slots } { $slots ->
        [one] miejsce
        [few] miejsca
       *[many] miejsc
    }{ $fits ->
        [1] , zmieści się w ekwipunku.
       *[0] , to { $boxes } { $boxes ->
            [one] shulker
            [few] shulkery
           *[many] shulkerów
        }.
    }
study_view-blocks-note = Policzone jak w grze: drzwi i łóżko to jeden przedmiot na dwa pola, podwójna płyta to dwie płyty. Powietrze, woda i lawa się nie liczą.

study_view-holders = { $n } { $n ->
        [one] pojemnik
        [few] pojemniki
       *[many] pojemników
    } w ramce
study_view-things-note = Razem z zawartością shulkerów. Kliknij przedmiot, a ramka pokaże, gdzie leży.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = najwięcej na { $at }
study_view-ore-by-height = { $name } według wysokości
study_view-ore-deep = W tym w łupku głębinowym: { $n }
study_view-ore-all = Pokaż wszystkie rudy
study_view-ore-note = W ramce widać tylko rudę. Kliknij rudę: zostanie tylko ona, a niżej zobaczysz, na jakich wysokościach leży.

study_view-mobs = Zwierzęta i moby
study_view-young = { $n ->
        [one] { $n } młode
        [few] { $n } młode
       *[many] { $n } młodych
    }
study_view-crops = Uprawy
study_view-ripe = dojrzałe: { $n }
study_view-farm-note = Dojrzałe to te, które można już zebrać.

study_view-saved = Wszystko jest tak jak przy ostatnim zapisie świata.
