# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Mody na szybkość, zasięg renderowania w sam raz dla komputera i pamięć dla gry.
speed-home = Gra się tnie? Podpowiem, które mody ją przyspieszą i co zmienić.
    .button = Przyspiesz grę

## The screen
speed-title = Gra się tnie?
speed-about = Co pomoże grze działać szybciej: mody na szybkość, to, co jej przeszkadza, jak daleko rysuje świat i ile ma pamięci.

speed-trouble = Co przeszkadza
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine i { $with } nie działają razem: gra może się nie uruchomić albo ciąć jeszcze bardziej. Lepiej zostaw { $with }.
    .button = Wyłącz OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } i { $second } robią to samo i sobie przeszkadzają. Wystarczy jeden.
    .button = Wyłącz { $second }
# $name: the shader pack.
speed-shaders = Shadery „{ $name }” są włączone. Wyglądają pięknie, ale dla karty graficznej to najcięższe. Jeśli gra się tnie, spróbuj bez nich.
    .button = Wyłącz shadery

speed-mods = Mody na szybkość
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Tylko znane mody.
       *[other] Tylko znane mody, których używają miliony graczy.
    } Sprawdzone na Modrinth: są dla { $game }.
speed-asking = Sprawdzam na Modrinth, co jest dla { $game }…
speed-no-loader = Mody instaluje się razem z loaderem modów: Fabric, NeoForge albo innym. Ta wersja gry go nie ma.
speed-offline = Nie udało się zapytać Modrinth. Sprawdź internet.
    .button = Spróbuj ponownie
speed-all-set = Wszystko, co najważniejsze dla szybkości, już jest.
# $names: the mods for speed that are here.
speed-already = Już są: { $names }
speed-install = Zainstaluj
    .tip = Pobiorę go z Modrinth razem ze wszystkim, czego potrzebuje. Można go usunąć w oknie „{ history-title }”.
speed-turn-on = Włącz
    .tip = Już tu jest, tylko wyłączony. Włączę go.
# $n: how many mods.
speed-install-all = Zainstaluj wszystkie: { $n }
    .tip = Pobiorę je z Modrinth razem ze wszystkim, czego potrzebują. Jeden przycisk w oknie „{ history-title }” przywróci wszystko jak było.

# What each mod does.
speed-mod-sodium = Rysuje świat dużo szybciej. Zwykle daje najwięcej klatek na sekundę.
speed-mod-embeddium = Rysuje świat dużo szybciej. To Sodium dla Forge i NeoForge.
speed-mod-lithium = Przyspiesza sam świat: stworzenia, mechanizmy, fizykę. W grze nic się nie zmienia.
speed-mod-canary = Przyspiesza sam świat: stworzenia, mechanizmy, fizykę. To Lithium dla Forge.
speed-mod-ferritecore = Gra potrzebuje mniej pamięci.
speed-mod-modernfix = Gra uruchamia się szybciej i bierze mniej pamięci.
speed-mod-immediatelyfast = Szybciej rysuje napisy, ikony i przedmioty na ekranie i w menu.
speed-mod-entityculling = Nie rysuje stworzeń i skrzyń schowanych za ścianami.
speed-mod-moreculling = Nie rysuje ścian bloków, których i tak nie widać, na przykład wewnątrz liści.
speed-mod-dynamicfps = Kiedy gra jest zminimalizowana albo jesteś w innym oknie, prawie nie obciąża komputera.
speed-mod-badoptimizations = Usuwa niepotrzebną pracę z niebem, światłem i mapami w ręce.
speed-mod-c2me = Szybciej tworzy i wczytuje nowe części świata.
speed-mod-scalablelux = Szybciej liczy światło, więc świat szybciej się wczytuje.
speed-mod-slipstream = Szybciej wyświetla gotowe klatki na ekranie Maca.
speed-mod-gla = Daje grze OpenGL 4.6 zamiast starszego 4.1 od Apple: potrzebują go złożone shadery i mody takie jak Voxy. Część jego kodu jest zamknięta: autor jej nie publikuje.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Zasięg renderowania
# $render, $sim: chunks now.
speed-distance-now = Teraz: zasięg renderowania { $render } { $render ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }, zasięg symulacji { $sim } { $sim ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }
speed-distance-about = Zasięg renderowania to, jak daleko widać świat. Zasięg symulacji to, jak daleko wokół ciebie świat żyje: rosną rośliny, chodzą stworzenia. Im mniej, tym lżej dla komputera.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = Komputer ma { $gb } GB pamięci. Da radę z zasięgiem renderowania { $render } i zasięgiem symulacji { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Zasięg renderowania jest już mniejszy i Modivi go nie zwiększy.
       *[sim] Zasięg symulacji jest już mniejszy i Modivi go nie zwiększy.
    }
speed-distance-ok = W sam raz dla komputera z { $gb } GB pamięci.
speed-distance-set = Ustaw { $render } i { $sim }
    .tip = Mgła będzie bliżej, a gra będzie działać szybciej. Można to cofnąć w oknie „{ history-title }”.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Gdy grze brakuje pamięci, przycina się albo wyłącza: wtedy daj jej więcej. Jeśli jej wystarcza, dodatkowa nie przyspieszy gry. { setup-memory-hint }
speed-no-file = Gra nie ma jeszcze własnych ustawień. Uruchom ją raz, a tutaj będzie można zmienić zasięg.
speed-next-start = Gra weźmie zmiany przy następnym uruchomieniu. Każdą można cofnąć w oknie „{ history-title }”.
