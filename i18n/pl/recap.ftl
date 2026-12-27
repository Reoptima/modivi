# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Podsumowanie świata
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } — { $to } { $year }
       *[no] { $from } { $since } — { $to } { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] postęp
        [few] postępy
       *[many] postępów
    } { $mods ->
        [yes] w grze i modach
       *[no] w grze
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minuty w świecie
           *[hours] Godziny w świecie
        }
        [way] Przebyta droga
        [foot] Pieszo
        [swum] Wpław
        [elytra] Na elytrach
        [horse] Na koniu
        [boat] Łódką
        [rail] Wagonikiem
        [mined] Wykopane bloki
        [diamonds] Wykopane złoża diamentu
        [mobs] Pokonane stworzenia
        [deaths] Śmierci
        [jumps] Skoki
        [bred] Rozmnożone zwierzęta
        [fish] Złowione ryby
        [trades] Transakcje z osadnikami
       *[slept] Noce w łóżku
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] minuta w świecie
                [few] minuty w świecie
               *[many] minut w świecie
            }
           *[hours] { $n ->
                [one] godzina w świecie
                [few] godziny w świecie
               *[many] godzin w świecie
            }
        }
        [way] { $unit ->
            [km] km drogi
           *[m] m drogi
        }
        [foot] { $unit ->
            [km] km pieszo
           *[m] m pieszo
        }
        [swum] { $unit ->
            [km] km wpław
           *[m] m wpław
        }
        [elytra] { $unit ->
            [km] km na elytrach
           *[m] m na elytrach
        }
        [horse] { $unit ->
            [km] km na koniu
           *[m] m na koniu
        }
        [boat] { $unit ->
            [km] km łódką
           *[m] m łódką
        }
        [rail] { $unit ->
            [km] km wagonikiem
           *[m] m wagonikiem
        }
        [mined] { $n ->
            [one] wykopany blok
            [few] wykopane bloki
           *[many] wykopanych bloków
        }
        [diamonds] { $n ->
            [one] wykopane złoże diamentu
            [few] wykopane złoża diamentu
           *[many] wykopanych złóż diamentu
        }
        [mobs] { $n ->
            [one] pokonane stworzenie
            [few] pokonane stworzenia
           *[many] pokonanych stworzeń
        }
        [deaths] { $n ->
            [one] śmierć
            [few] śmierci
           *[many] śmierci
        }
        [jumps] { $n ->
            [one] skok
            [few] skoki
           *[many] skoków
        }
        [bred] { $n ->
            [one] rozmnożone zwierzę
            [few] rozmnożone zwierzęta
           *[many] rozmnożonych zwierząt
        }
        [fish] { $n ->
            [one] złowiona ryba
            [few] złowione ryby
           *[many] złowionych ryb
        }
        [trades] { $n ->
            [one] transakcja z osadnikami
            [few] transakcje z osadnikami
           *[many] transakcji z osadnikami
        }
       *[slept] { $n ->
            [one] noc w łóżku
            [few] noce w łóżku
           *[many] nocy w łóżku
        }
    }

## The window: what is on the picture

recap-numbers = Liczby
recap-numbers-none = Gra nie policzyła jeszcze niczego dla tego gracza. Liczby pojawią się po pierwszych minutach w świecie.
recap-feats-none = Ten gracz nie ma jeszcze postępów.
# Over the list. $most: no more find room on the picture.
recap-picked = Wybrano { $n } z { $most }
recap-picked-all = Wybrano { $most } z { $most }, więcej się nie zmieści
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Tło
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Dom
        [start] Punkt odrodzenia
        [loved] Ulubione miejsce
        [last] Ostatnie miejsce
       *[map] Mapa
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] przy twoim łóżku
           *[no] przy łóżku gracza
        }
        [start] gdzie zaczyna się świat
        [last] { $you ->
            [yes] miejsce twojego wyjścia ze świata
           *[no] gdzie gracz opuścił świat
        }
        [map-home] z góry, wokół domu
       *[map] z góry
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] tu spędzasz najwięcej czasu
       *[no] tu spędzono najwięcej czasu
    }
recap-own = Wybierz widok…
recap-own-about = otwórz świat i go znajdź
recap-shot = Zrzut ekranu…
recap-shot-about = zrobiony w grze (F2)
# The same place from another side.
recap-other = Inne ujęcie
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Wschód słońca
        [day] Dzień
        [dusk] Zachód słońca
       *[night] Noc
    }
# For a screen reader: the button above.
recap-hour-is = Pora dnia: { $hour }
recap-looking = Szukamy ładnego widoku…
recap-drawing = Rysujemy widok…
recap-no-3d = Karta graficzna nie może narysować tego świata w 3D, więc tłem może być mapa albo zrzut ekranu.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Nie udało się otworzyć tego zrzutu: { $error }
recap-shot-kind = to nie jest obrazek PNG ani JPG
recap-shot-big = obrazek jest za duży
# The title of the system's window that picks a file.
recap-shot-pick = Zrzut ekranu

## Finding a view oneself, in the world's 3D map

recap-own-hint = Znajdź widok, który ci się podoba. Na obrazku będzie to, co jest w ramce.
recap-own-take = Użyj tego widoku
recap-own-leave = Wróć bez niego

## Done with it

recap-copy = Skopiuj
recap-copied = Obrazek skopiowany: możesz go wkleić na czat.
recap-save = Zapisz obrazek
# $file: the picture's name.
recap-saved = Obrazek jest w „Pobranych”: { $file }
recap-save-failed = Nie udało się zapisać obrazka: { $error }
recap-show = Pokaż w folderze
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Obrazek. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Podsumowanie świata
