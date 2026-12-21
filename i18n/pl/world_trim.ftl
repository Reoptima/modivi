# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Zniknie przy przycinaniu
world_trim-here-picked = Zniknie: zaznaczone ręcznie
world_trim-here-important = Zniknie: zaznaczone ręcznie, choć jest tu coś ważnego
world_trim-here-pinned = Zostanie: przypięte ręcznie
world_trim-here-guarded = Zostanie: w pobliżu jest coś ważnego
world_trim-here-stays = { $n ->
        [0] Zostanie: według czasu nic nie usuwamy
       *[other] Zostanie: gracze byli tu dłużej niż { $n } min
    }
world_trim-here-recent = Zostanie: ktoś był tu niedawno
world_trim-here-played = Zostanie: do { $n } { $n ->
        [one] chunka
       *[other] chunków
    } od miejsc, gdzie grano
world_trim-here-finished = Zostanie: gra dokończyła to miejsce
world_trim-here-unreadable = Zostanie: nie udało się odczytać

## The ways to trim
world_trim-ways = Jak przyciąć
world_trim-way-gentle = Ostrożnie
    .text = Tylko niedokończone krawędzie świata, które gra zaczęła i porzuciła.
world_trim-way-usual = Zwykle
    .text = Tam, gdzie gracze byli krócej niż { $minutes } min, dalej niż { $margin } { $margin ->
        [one] chunk
        [few] chunki
       *[many] chunków
    } od miejsc, gdzie grali. Nie rusza { $radius } { $radius ->
        [one] chunka
        [few] chunków
       *[many] chunków
    } wokół ważnych rzeczy.
world_trim-way-strong = Mocno
    .text = Tam, gdzie gracze byli krócej niż { $minutes } min. Nie rusza { $radius } { $radius ->
        [one] chunka
        [few] chunków
       *[many] chunków
    } wokół ważnych rzeczy.
world_trim-way-stronger = Bardzo mocno
    .text = Tam, gdzie gracze byli krócej niż { $minutes } min. Nie rusza { $radius } { $radius ->
        [one] chunka
        [few] chunków
       *[many] chunków
    } wokół ważnych rzeczy.
world_trim-way-own = Własny
    .text = Tak, jak ustawiono w „{ world_trim-tune }”.
world_trim-tune = Dostosuj
world_trim-tune-edges = Przy „{ world_trim-way-gentle }” czas i dawność się nie liczą: znikają tylko niedokończone krawędzie.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Ten chunk zostanie, cokolwiek powiedzą zasady
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Ten chunk zniknie, nawet jeśli zasady go zostawiają
world_trim-card-rules = Jak zdecydują zasady
    .tip = Zniknie albo zostanie — jak zdecydują zasady wyżej

## Trimming
world_trim-title = Przycinanie terenu
    .text = Usuwa ze świata miejsca, w których gracze prawie nie bywali, i świat robi się mniejszy. Jeśli ktoś tam później pójdzie, gra stworzy te miejsca od nowa — takie, jakie były przed graczami.
world_trim-time = { $n ->
        [0] Nie usuwać niczego według czasu
       *[other] Usunąć, gdzie gracze byli krócej niż { $n } min
    }
world_trim-radius = Nie ruszać wokół graczy, łóżek, znaczników i cennych rzeczy: { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    } ({ $blocks } { $blocks ->
        [one] blok
        [few] bloki
       *[many] bloków
    })
    .tip = Chunk to kawałek świata 16 × 16 bloków. Skrzynie i beczki chronią tylko swój chunk.
world_trim-margin = { $n ->
        [0] Bez zapasu wokół miejsc, gdzie grano
       *[other] Wokół miejsc, gdzie grano, { $n ->
            [one] zostaje { $n } chunk
            [few] zostają { $n } chunki
           *[many] zostaje { $n } chunków
        }
    }
    .tip = Miejsca, gdzie gracze spędzili co najmniej czas podany wyżej. Ziemię wokół nich widać stamtąd, a gra i mody i tak tworzą ją wokół gracza. Niedokończone krawędzie znikają także tutaj.
world_trim-margin-from = { $who ->
        [mod] { $name } tworzy ziemię do { $far } { $far ->
                [one] chunka
               *[other] chunków
            } wokół gracza.
        [lan] { $name } tworzy ziemię do { $far } { $far ->
                [one] chunka
               *[other] chunków
            } wokół gracza, gdy świat jest otwarty przyciskiem „Udostępnij w LAN” albo działa na serwerze.
       *[game] Gra tworzy ziemię do { $far } { $far ->
                [one] chunka
               *[other] chunków
            } wokół gracza: tak ustawiono jej „Zasięg render.”.
    }
world_trim-opened = Zostawiaj otwarte skrzynie
    .tip = Miejsca, gdzie ktoś tylko otworzył skrzynię i poszedł dalej. Po odznaczeniu one też mogą zniknąć i znów będą tam zamknięte skrzynie.
world_trim-age = { $n ->
        [0] Nieważne, kiedy ktoś był tam ostatnio
        [7] I gdzie nikogo nie było od tygodnia
        [30] I gdzie nikogo nie było od miesiąca
        [90] I gdzie nikogo nie było od trzech miesięcy
        [180] I gdzie nikogo nie było od pół roku
        [365] I gdzie nikogo nie było od roku
       *[other] I gdzie nikogo nie było od { $n } dni
    }
    .tip = Miejsca, gdzie ktoś był niedawno, zostają, nawet jeśli spędził tam mało czasu.
world_trim-all = We wszystkich wymiarach
    .tip = { world_trim-ask-all }
world_trim-hand = Zaznacz ręcznie
    .text = Wybierz „{ world_trim-tool-keep }” albo „{ world_trim-tool-cut }” i prowadź myszką po mapie. Albo kliknij chunk i zdecyduj w jego karcie.
world_trim-tool-look = Oglądaj
world_trim-tool-keep = Zostaw
world_trim-tool-cut = Usuń
world_trim-tool-erase = Zmaż zaznaczenia
world_trim-brush = Pędzel:
world_trim-brush-frame = Ramką
    .tip = Przeciągnij ramkę lub kliknij dwa rogi. Naciśnij Enter w każdym rogu. Strzałki przesuwają środek o jeden chunk. Esc anuluje pierwszy róg.
world_trim-hand-count = Przypięte: { $keep }, do usunięcia ręcznie: { $cut }
world_trim-hand-clear = Wyczyść zaznaczenia
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Cofnij
    .tip = Cofnij: { $step }
    .none = Nie ma czego cofnąć.
world_trim-redo = Ponów
    .tip = Ponów: { $step }
    .none = Nie ma czego ponowić.
    .keys = { $redo } lub { $also }
world_trim-undone = Cofnięto: { $step }
world_trim-redone = Ponowiono: { $step }
world_trim-undo-trimmed = Przycięcie jest już zapisane w świecie: cofnąć je można w oknie „{ history-title }”.
# A step; $n: the chunks it changed.
world_trim-step-keep = „{ world_trim-tool-keep }” na { $n } { $n ->
        [one] chunku
       *[other] chunkach
    }
world_trim-step-cut = „{ world_trim-tool-cut }” na { $n } { $n ->
        [one] chunku
       *[other] chunkach
    }
world_trim-step-erase = „{ world_trim-tool-erase }” na { $n } { $n ->
        [one] chunku
       *[other] chunkach
    }
world_trim-step-rules = „{ world_trim-card-rules }” na { $n } { $n ->
        [one] chunku
       *[other] chunkach
    }
world_trim-step-clear = „{ world_trim-hand-clear }”
world_trim-step-spare = „{ world_trim-spare }” na { $n } { $n ->
        [one] chunku
       *[other] chunkach
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = „{ $way }”
world_trim-step-tune = zmiana w „{ world_trim-tune }”
world_trim-key-stays = Zostanie
world_trim-key-goes = Zniknie
world_trim-key-guarded = Zostanie: w pobliżu coś ważnego
world_trim-key-pinned = Przypięte ręcznie
world_trim-key-picked = Usunąć ręcznie
world_trim-key-important = Usunąć ręcznie, ale jest tam coś ważnego
world_trim-plan-chunks = Zniknie { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    } z { $all }
world_trim-plan-size = Teren świata zmniejszy się o { $size }
world_trim-plan-backup = Stare pliki trafią najpierw do kopii zapasowej, żeby przycinanie dało się cofnąć.
world_trim-plan-unreadable = Chunki, których nie udało się odczytać: { $n }. Nie ruszamy ich.
world_trim-warn = { $n ->
        [one] W miejscu zaznaczonym ręcznie jest coś ważnego
       *[other] W miejscach zaznaczonych ręcznie jest coś ważnego
    }
world_trim-warn-time = Gracze byli tam do { $time }
world_trim-warn-mark = W pobliżu: { $what }
world_trim-warn-near = W pobliżu jest coś cennego
world_trim-warn-finds = Jest tam: { $what }
world_trim-spare = Nie usuwaj ważnego
    .tip = Zdejmij zaznaczenie „{ world_trim-tool-cut }” z miejsc, gdzie jest coś ważnego. Zostaną.
world_trim-show = Pokaż
    .tip = Pokaż te miejsca na mapie
world_trim-spared = { $n ->
        [one] Zostanie { $n } chunk z czymś ważnym
        [few] Zostaną { $n } chunki z czymś ważnym
       *[many] Zostanie { $n } chunków z czymś ważnym
    }
world_trim-shown = Miejsca z czymś ważnym: { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }
world_trim-trimming = Przycinam: { $done } z { $all }
world_trim-go = Przytnij…
    .reading = Najpierw trzeba doczytać świat do końca
    .none = Nie ma czego usuwać: przesuń suwak albo zaznacz miejsca ręcznie
    .game = Najpierw zamknij grę
    .elsewhere = Ten świat leży w folderze innej gry. Wybierz tę grę w Modivi, a wtedy będzie można go przyciąć
world_trim-game-open = Gra jest otwarta: zamknij ją i spróbuj ponownie.
world_trim-done = Usunięto { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }, teren świata zmniejszył się o { $size }
world_trim-skipped = Plików pozostawionych bez zmian: { $n }.
world_trim-stopped = Gra jest otwarta. Przycinanie zatrzymano. Pozostałe pliki są bez zmian.

## The question before trimming
world_trim-ask = Przyciąć „{ $name }”?
world_trim-ask-what = W wymiarze „{ $place }” zniknie { $n } { $n ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }. Teren świata zmniejszy się o { $size }.
world_trim-ask-all = Przycinanie obejmie wszystkie wymiary. Chronione chunki zostają we wszystkich wymiarach. Ręczne usuwanie działa tylko tutaj.
world_trim-ask-again = Gdy ktoś znów przyjdzie w te miejsca, gra stworzy je od nowa — takie, jakie były przed graczami: bez budowli i śladów.
world_trim-ask-backup = Stare pliki trafią do kopii zapasowej. Miejsce na dysku zwolni się, gdy usuniesz tę kopię w oknie „{ history-title }” albo w „Miejscu na dysku”.
world_trim-ask-undo = Cofnąć można w oknie „{ history-title }”. Najlepiej zanim znów zagrasz w tym świecie: cofnięcie przywróci te części świata w całości, takie, jakie są teraz.
world_trim-ask-go = Przytnij
world_trim-ask-wait = Poczekaj kilka sekund i jeszcze raz zobacz, co zniknie

world_trim-close = Zatrzymać przycinanie i zamknąć Modivi po zapisaniu regionu? Zmiany można cofnąć w „{ history-title }”.
world_trim-discard = Zamknąć i stracić ręczne oznaczenia przycinania we wszystkich wymiarach?
world_trim-finishing = Kończę zapis regionu…
world_trim-cancelled = Przycinanie zatrzymane. Pozostałe regiony są bez zmian.
world_trim-busy = Poczekaj na zakończenie zmian w kolejce.
