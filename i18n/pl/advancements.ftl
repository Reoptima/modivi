# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Czarny
        [cat-black] Czarno-biały
        [cat-british_shorthair] Brytyjski krótkowłosy
        [cat-calico] Trójkolorowy
        [cat-jellie] Jellie
        [cat-persian] Perski
        [cat-ragdoll] Ragdoll
        [cat-red] Rudy
        [cat-siamese] Syjamski
        [cat-tabby] Pręgowany
        [cat-white] Biały
        [wolf-ashen] Popielaty
        [wolf-black] Czarny
        [wolf-chestnut] Kasztanowy
        [wolf-pale] Blady
        [wolf-rusty] Rdzawy
        [wolf-snowy] Śnieżny
        [wolf-spotted] Cętkowany
        [wolf-striped] Prążkowany
        [wolf-woods] Leśny
        [frog-cold] Zimna
        [frog-temperate] Umiarkowana
        [frog-warm] Ciepła
       *[other] { $name }
    }

## The tab

advancements-reading = Czytamy postępy gry i modów…
advancements-lost = Nie znaleziono pliku gry, a w nim są nazwy i warunki postępów. Uruchom grę raz i otwórz świat ponownie.
advancements-old = W tej wersji gry nie ma jeszcze takich postępów: pojawiły się w wersji 1.12.
advancements-empty = W tej grze nie ma żadnego postępu z nazwą.
advancements-page-left = Co zostało
advancements-page-days = Historia
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Podsumowanie świata…
    .tip = Obrazek na pamiątkę albo dla znajomych: widok z tego świata, liczby i postępy.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Czyje postępy: { $name }
advancements-you = to ty
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Inni gracze

## The tiles and the lists

advancements-all = Wszystko razem
advancements-of = { $n } z { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = jeszcze { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }
advancements-rest = jeszcze { $n }
advancements-nearly = Prawie gotowe
advancements-nearly-none = Na razie nic nie jest zaczęte. Wybierz u góry grę albo mod, żeby zobaczyć wszystko, co można osiągnąć.
advancements-hidden = Ukryte postępy: { $n }. Gra pokaże je, gdy zostaną dokonane.
advancements-unknown = { $n ->
        [one] Dokonano jeszcze { $n } postępu, ale jego nazwy tu nie ma: pewnie pochodzi z moda, którego
        [few] Dokonano jeszcze { $n } postępów, ale ich nazw tu nie ma: pewnie pochodzą z modów, których
       *[many] Dokonano jeszcze { $n } postępów, ale ich nazw tu nie ma: pewnie pochodzą z modów, których
    } nie ma teraz w grze.

## One advancement

advancements-done = dokonany
advancements-done-on = dokonany { $date }
advancements-date = { $date } { $year }
advancements-not-yet = jeszcze nie
advancements-left = zostało { $n }
advancements-found = Gotowe { $n } z { $all }
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Brakuje: { $names }
advancements-lacking = Czego brakuje
advancements-any = Wystarczy dowolne
advancements-or = { $a } albo { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } albo jeszcze { $n } do wyboru
advancements-show = Pokaż
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] trzeba zjeść
        [beat] trzeba pokonać
        [breed] trzeba rozmnożyć
        [tame] trzeba oswoić
        [get] trzeba zdobyć
        [make] trzeba zrobić
        [put] trzeba postawić
       *[visit] trzeba odwiedzić
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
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
advancements-land-here = tuż obok
advancements-land-seen = jest na zbadanym terenie
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = nie ma na zbadanym terenie
advancements-land-under = pod ziemią, nie widać na mapie
advancements-land-looking = szukamy na mapie…
advancements-fair = Uczciwa gra jest włączona: szukamy tylko tam, gdzie gracze już byli.

## The days

advancements-days-none = Tu pojawią się dni, w których dokonano postępów.
advancements-day = { $n } { $n ->
        [one] postęp
        [few] postępy
       *[many] postępów
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] stycznia
        [2] lutego
        [3] marca
        [4] kwietnia
        [5] maja
        [6] czerwca
        [7] lipca
        [8] sierpnia
        [9] września
        [10] października
        [11] listopada
       *[12] grudnia
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] poniedziałek
        [2] wtorek
        [3] środa
        [4] czwartek
        [5] piątek
        [6] sobota
       *[7] niedziela
    }
