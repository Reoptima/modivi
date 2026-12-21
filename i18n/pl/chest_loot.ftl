# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Sprawdź, co jest w środku
    .tip = Modivi policzy łup tak samo, jak zrobi to gra przy otwarciu.
chest_loot-fair = W uczciwej grze Modivi nie podpowiada, co leży w nieotwartych pojemnikach. Uczciwą grę wyłącza się przyciskiem „Uczciwa gra” na mapie.
# Suspicious sand or gravel.
chest_loot-unbrushed = Nikt go jeszcze nie odkopał.

## What the game will put there
chest_loot-sealed = Jeszcze nikt tego nie otwierał. Po otwarciu w środku będzie to.
chest_loot-brushed = Po odkopaniu pędzlem wypadnie:
chest_loot-hover = Po otwarciu w środku będzie:
# Under a thing the game will put there.
chest_loot-coming = Pojawi się tutaj po otwarciu.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Będzie: { $what }
chest_loot-nothing = Po otwarciu w środku nic nie będzie.
# The title's tip: $id, a loot table's name.
chest_loot-table = Tabela łupów: { $id }
chest_loot-anyone = Nieważne, kto go otworzy: gracz, lej czy wybuch.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Policzone bez szczęścia. Jeśli otwierający będzie miał efekt „Szczęście”, wypadnie co innego.
chest_loot-code = { $n ->
        [one] Mod { $mods } może dodać tu własne rzeczy: nie ma ich tutaj, a wtedy reszta trafi do innych miejsc.
       *[other] Mody { $mods } mogą dodać tu własne rzeczy: nie ma ich tutaj, a wtedy reszta trafi do innych miejsc.
    }
chest_loot-code-any = { $n ->
        [one] Może się różnić: { $mods } zmienia łupy swoim kodem, a których pojemników to dotyczy, z plików się nie dowiesz.
       *[other] Może się różnić: { $mods } zmieniają łupy swoim kodem, a których pojemników to dotyczy, z plików się nie dowiesz.
    }
chest_loot-rule = { $n ->
        [one] Może się różnić: w tabeli jest reguła moda { $mods }, której Modivi nie zna.
       *[other] Może się różnić: w tabeli są reguły modów { $mods }, których Modivi nie zna.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] Tabela łupu { $tables } jest zapisana dla starych wersji: gra pomija część jej reguł, a Modivi liczy tak samo.
       *[other] Tabele łupu { $tables } są zapisane dla starych wersji: gra pomija część ich reguł, a Modivi liczy tak samo.
    }
chest_loot-items = Może się różnić: jakie zaklęcia dostanie rzecz z moda, zależy od jej cech, a tych nie ma w plikach.
chest_loot-map = Dokąd prowadzi mapa, gra zdecyduje przy otwarciu. Jeśli nie znajdzie odpowiedniego miejsca, mapy nie będzie.
chest_loot-biome = Może się różnić: tabela patrzy na biom, a biomu tego miejsca nie da się odczytać.
chest_loot-opener = Może się różnić: co wypadnie, zależy od tego, kto otworzy.
chest_loot-world = Może się różnić: co wypadnie, zależy od świata w chwili otwarcia: od pogody, pory dnia, budowli.
chest_loot-odd = Może się różnić: w tabeli jest reguła, którą Modivi liczy inaczej niż gra.
chest_loot-lost = { $n ->
        [one] Jeszcze { $n } rzecz się nie zmieści: gra jej nie włoży.
        [few] Jeszcze { $n } rzeczy się nie zmieszczą: gra ich nie włoży.
       *[many] Jeszcze { $n } rzeczy się nie zmieści: gra ich nie włoży.
    }
chest_loot-loose = Jak gra rozłoży to po miejscach, nie da się przewidzieć: pojemnik moda ma własną liczbę miejsc.

## What is not known
chest_loot-seed = Co jest w środku, nie da się wiedzieć z góry: gra wybierze to przy otwarciu.
chest_loot-seed-brushed = Co w nim jest, nie da się wiedzieć z góry: gra wybierze to przy odkopaniu.
chest_loot-version = Dla Minecrafta { $version } Modivi nie umie jeszcze liczyć łupów z góry.
# $id, a loot table's name.
chest_loot-missing = Tabeli łupów { $id } nie ma ani w grze, ani w modach: najpewniej będzie pusto.
chest_loot-broken = Modivi nie zdołał odczytać tabeli łupów { $id }: co jest w środku, tutaj się nie dowiesz.
# $list, things' names.
chest_loot-could = Może się okazać: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Jeszcze { $n } nieotwarty pojemnik: sprawdź, co w nim jest
        [few] Jeszcze { $n } nieotwarte pojemniki: sprawdź, co w nich jest
       *[many] Jeszcze { $n } nieotwartych pojemników: sprawdź, co w nich jest
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Liczę, co leży w { $n } nieotwartym pojemniku…
       *[other] Liczę, co leży w { $n } nieotwartych pojemnikach…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, jeszcze nikt tego nie otwierał
chest_loot-place-brushed = Podejrzany piasek lub żwir, jeszcze nikt tego nie odkopał
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Może się różnić
