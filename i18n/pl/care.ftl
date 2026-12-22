# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Przypnij tę wersję
care-pin-tip = Wtedy „Zaktualizuj wszystko” nie ruszy tego pliku i nie będzie przy nim znaku aktualizacji. Sam możesz go zaktualizować zawsze.
care-pin-on = Przypięty: „Zaktualizuj wszystko” go nie rusza.
care-pin-held = Jest nowa wersja { $version }, ale plik jest przypięty, więc sam się nie zaktualizuje.
care-pin-update = Mimo to zaktualizuj
care-pin-update-tip = Zostanie przypięty — już na nowej wersji.
care-pin-mark = Przypięty: „Zaktualizuj wszystko” go nie rusza
care-pin-mark-held = Przypięty. Nowa wersja: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = „{ $a }” i „{ $b }” nie działają razem: oba zmieniają sposób, w jaki gra rysuje świat. Gra może się nie uruchomić albo się wysypać.
care-known-shaders = „{ $a }” i „{ $b }” nie działają razem: oba dodają shadery i sobie przeszkadzają. Gra może się nie uruchomić albo się wysypać.
care-known-replaced = „{ $b }” potrafi już wszystko, co robił „{ $a }”, a razem sobie przeszkadzają.
care-known-fix = Wyłącz „{ $name }”

## Abandoned mods
care-stale = „{ $name }” dawno nie był aktualizowany: ostatnio ponad { $years ->
        [1] rok
        [few] { $years } lata
       *[other] { $years } lat
    } temu, a na Modrinth nie ma jego wersji dla { $mc }. Dopóki działa, wszystko w porządku.
care-archived = Autorzy nie rozwijają już „{ $name }”: na Modrinth jest w archiwum. Dopóki działa, wszystko w porządku.
care-stale-home = { care-stale } Podobne mody są na jego stronie.
care-archived-home = { care-archived } Podobne mody są na jego stronie.
care-similar = Podobne mody
care-similar-wait = Szukam podobnych modów…
care-similar-none = Nie znalazłem podobnych modów do twojej gry.
care-similar-error = Nie udało się poszukać podobnych modów: { $error }
care-similar-tip = Otwórz stronę tego moda
care-similar-line = { $author } · { $count } { $n ->
        [one] pobranie
        [few] pobrania
       *[many] pobrań
    } · { $about }
