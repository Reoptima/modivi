# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Przeciągnij mapę myszką, kółkiem przybliżasz i oddalasz. Kliknij miejsce, aby zobaczyć, co tam jest.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Warstwy
    .tip = Kolory mapy i co na niej pokazać
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Uczciwa gra
    .on = Mapa jak w przetrwaniu: teren, który gracze mogli zobaczyć, i budowle, do których podeszli. Reszta jest we mgle; bez podziemi i przyzywaczy, przekrój tylko w Netherze. Kliknij, by pokazać wszystko.
    .off = Pokaż mapę jak w przetrwaniu: mgła tam, gdzie gracze nie mogli zajrzeć, bez podziemi, przyzywaczy i budowli, do których nie podeszli.
# Under the pointer, over land in fair play's fog.
world_map-fog = We mgle: gracze nigdy nie widzieli tak daleko
world_map-bare-back = Przywróć wszystko na mapę (F1 lub Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Przyciski ruchu
    .tip = Strzałki, obrót, w górę i w dół, bliżej i dalej jako przyciski, dla tych, którym mysz lub klawisze sprawiają trudność. Mysz i klawisze działają też bez nich.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Podpowiedź
    .tip = Pokaż lub ukryj podpowiedź na dole
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listy
    .tip = Gracze, znaczniki, budowle, cenne rzeczy i ślady graczy
# For a screen reader: the map's name, and what is said after it.
world_map-map = Mapa świata
    .tip = Strzałki przesuwają mapę, plus i minus przybliżają i oddalają, Home — do gracza, M — widok 3D. Wszystko, co jest na mapie, jest też w „Listach”.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = W tym świecie nie ma zapisanego terenu — mapa nie ma czego pokazać.
    .old = Teren tego świata jest zapisany w formacie bardzo starych wersji gry (przed 1.2) — Modivi nie umie go narysować.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Do gracza (Home)
    .none = W tym wymiarze nie ma graczy
world_map-whole = Cały świat
world_map-nearer = Bliżej (+)
world_map-farther = Dalej (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Przesuń mapę w lewo (strzałka w lewo)
world_map-up = Przesuń mapę w górę (strzałka w górę)
world_map-down = Przesuń mapę w dół (strzałka w dół)
world_map-right = Przesuń mapę w prawo (strzałka w prawo)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Wysokość
world_map-height-top = Powierzchnia
    .tip = Teren z góry, tak jak widać go z nieba.
world_map-height-whole = Całość
    .tip = Cały Nether, bez przekroju.
world_map-height-slice = Przekrój
    .tip = Widać to, co jest pod tą wysokością, jak na minimapie Xaero w jaskiniach.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Widok 3D (M): obszar wokół wybranego chunka (próba)
    .back = Wróć do mapy (M lub Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Część świata w 3D
    .tip = Strzałki i W A S D przesuwają, Q i E obracają, R i F pochylają, plus i minus przybliżają i oddalają, C przybliża obraz, M lub Esc wraca do mapy.
# Along the view's bottom.
world_map-3d-hint = Przeciągnij, aby przesunąć, prawym przyciskiem — aby obrócić; kółkiem przybliżasz i oddalasz. C przybliża obraz, M wraca do mapy.
world_map-3d-making = Buduję obszar…
world_map-3d-empty = Nie ma tu zapisanego terenu — nie ma czego pokazać.
world_map-3d-unsupported = Karta graficzna tego komputera nie potrafi pokazać widoku 3D.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Pokaż obszar { $n } × { $n } { $n ->
            [one] chunka
           *[other] chunków
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Obróć w lewo (Q)
world_map-3d-right = Obróć w prawo (E)
world_map-3d-up = Patrz z góry (R)
world_map-3d-down = Patrz z boku (F)
world_map-3d-move-left = Przesuń w lewo (strzałka w lewo lub A)
world_map-3d-move-ahead = Przesuń do przodu (strzałka w górę lub W)
world_map-3d-move-back = Przesuń do tyłu (strzałka w dół lub S)
world_map-3d-move-right = Przesuń w prawo (strzałka w prawo lub D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Zasięg
    .tip = Teren wokół widać na około { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    } w każdą stronę. Im bliżej, tym lżej dla karty graficznej.
world_map-3d-reach-near = Blisko
world_map-3d-reach-middle = Średnio
world_map-3d-reach-far = Daleko
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Orbita
    .tip = Kamera krąży wokół punktu, na który patrzy
world_map-3d-fly = Lot
    .tip = Leć sam, jak obserwator w grze: W A S D, spacja w górę, Shift w dół
# A tick while flying: off, one walks.
world_map-3d-through = Przez bloki
    .tip = Odznacz (albo naciśnij N), aby latać jak w trybie kreatywnym: ściany cię zatrzymują, dwa razy spacja — stanąć lub wzlecieć.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Widok 3D
    .tip = Niebo i pora dnia, piękna grafika, co pokazywać i jakość.
world_map-3d-sky = Niebo
world_map-3d-show = Pokazuj
world_map-3d-quality = Jakość
world_map-3d-own = Własna
world_map-3d-parts = Obszar i zasięg
world_map-3d-light-fancy = Z piękną grafiką światło jest zawsze włączone.
world_map-3d-hour-strip = Przeciągnij słońce: pora dnia. Strzałki przesuwają o kwadrans.
world_map-3d-saving = Oszczędnie
    .tip = Mniej pamięci i pracy dla karty graficznej: obszar 8 × 8, tylko bliski teren.
world_map-3d-usual = Zwykle
    .tip = Obszar 16 × 16, cały daleki teren, jego bliska część z bloków.
world_map-3d-full = W pełni
    .tip = Jak „Zwykle”, a teren z bloków widać dużo dalej.
world_map-3d-size = Obszar
world_map-3d-fine = Odległy teren
    .tip = Prawdziwe bloki z teksturami i drzewami do { $n } bloków wokół (0: tylko kolor i wysokość)
world_map-3d-fine-plain = Prosty
world_map-3d-fine-blocks = Z bloków
world_map-3d-fine-all = Z bloków, dalej
world_map-3d-things = Stworzenia i przedmioty
    .tip = Zwierzęta, potwory, osadnicy, stojaki, ramki, obrazy i rzeczy na ziemi — tam, gdzie zapisała je gra.
world_map-3d-roof = Dach Netheru
    .tip = Warstwa skały macierzystej nad całym Netherem i to, co na niej leży. Bez dachu z góry widać jaskinie pod nim.
world_map-3d-thing-baby = Młode
world_map-3d-thing-tame = Oswojone
world_map-3d-thing-health = Zdrowie: { $n }
world_map-3d-thing-wears = Założone: { $list }
world_map-3d-thing-inside = W środku: { $list }
world_map-3d-hour = Pora dnia
    .tip = Tylko w tym widoku: w samym świecie nic się nie zmienia.
world_map-3d-hour-plain = Zawsze jasno
world_map-3d-hour-world = Jak w świecie
world_map-3d-hour-dawn = Wschód słońca
world_map-3d-hour-noon = Dzień
world_map-3d-hour-dusk = Zachód słońca
world_map-3d-hour-night = Noc
world_map-3d-fancy = Piękna grafika
    .tip = Cienie słońca, miękkie światło, fale i odbicia, chmury, pogoda. Karta graficzna pracuje dużo więcej, a Modivi zajmuje więcej pamięci.
world_map-3d-fancy-none = Karta graficzna tego komputera nie może pokazać pięknej grafiki.
world_map-3d-weather-clear = Bezchmurnie
world_map-3d-weather-cloudy = Pochmurno
world_map-3d-weather-rain = Deszcz
world_map-3d-weather-snow = Śnieg
world_map-3d-shoot = Obraz widoku bez przycisków — do folderu Pobrane (F2)
world_map-3d-light = Światło jak w grze
    .tip = Pochodnie, lawa i okna świecą tak, jak zapisano w świecie. Jaskinie nigdy nie są całkiem ciemne.
world_map-3d-moving = Woda, ogień, liście i trawa się ruszają
    .tip = Gdy to włączone, karta graficzna pracuje cały czas.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Kliknij, aby zobaczyć, co jest w środku
world_map-3d-chest-right = Prawy przycisk — zobacz, co jest w środku
world_map-3d-chest-player-click = Kliknij, aby zobaczyć, co ma przy sobie
world_map-3d-chest-player-right = Prawy przycisk — zobacz, co ma przy sobie
world_map-3d-chest-none = Nie ma tu czego otworzyć.
world_map-3d-chest-player = Gracz
world_map-3d-chest-worn = Założone
world_map-3d-chest-hand = Druga ręka
world_map-3d-chest-carried = Ekwipunek
world_map-3d-chest-ender = Skrzynia Endu
world_map-3d-chest-ender-of = Skrzynia Endu: { $who }
world_map-3d-chest-more = Ręce i reszta
world_map-3d-chest-taken = Zajęte: { $n } z { $all }
world_map-3d-chest-hint = Małe kwadraciki w rogu oznaczają, że coś jest w środku. Kliknij, żeby otworzyć; Esc — wstecz.
world_map-3d-chest-free = { $name }: puste
world_map-3d-chest-look = { $name } (dla wyglądu)
world_map-3d-chest-place = { $place ->
    [head] Głowa
    [chest] Tułów
    [legs] Nogi
    [feet] Stopy
   *[hand] Druga ręka
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Wytrzymałość: { $left } z { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] blok
        [few] bloki
       *[many] bloków
    }
world_map-3d-north = Obróć na północ
world_map-3d-surface = Na powierzchnię
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, kierunek: { $way ->
        [north] północ
        [east] wschód
        [south] południe
       *[west] zachód
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, kierunek: { $way ->
        [north] północ
        [east] wschód
        [south] południe
       *[west] zachód
    }, { $speed } { $speed ->
        [one] blok
        [few] bloki
       *[many] bloków
    } na sekundę
# Buttons while flying.
world_map-3d-rise = Wyżej (spacja)
world_map-3d-sink = Niżej (Shift)
world_map-3d-faster = Szybciej (plus lub kółko)
world_map-3d-slower = Wolniej (minus lub kółko)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Kliknij widok, aby rozglądać się myszą, Esc ją puszcza. W A S D, aby lecieć, spacja i Shift w górę i w dół, Ctrl szybciej, kółko zmienia prędkość, C przybliża obraz, M wraca do mapy. { $mode ->
        [through] N — lot między blokami, jak w trybie kreatywnym.
       *[soars] Dwa razy spacja, aby iść, N — przez bloki.
    }
world_map-3d-walk-hint = Kliknij widok, aby rozglądać się myszą, Esc ją puszcza. W A S D, aby iść, spacja to skok, Ctrl to bieg, Shift to skradanie, C przybliża obraz, M wraca do mapy. Dwa razy spacja, aby lecieć, N — przez bloki.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Dojrzałe
world_map-3d-grown = Wyrosło w { $n }%
world_map-3d-power = Sygnał: { $n } z 15
world_map-3d-honey = Miód: { $n } z { $all }
world_map-3d-zoom = Przybliż obraz (przytrzymaj C, kółko — mocniej)
world_map-3d-gate-none = Tam, dokąd prowadzi ten portal, nikt jeszcze nie był: { $place }.
world_map-3d-gate-click = Kliknij, żeby przejść przez portal
world_map-3d-gate-right = Wleć lub kliknij prawym, żeby przejść przez portal
world_map-3d-live = Świat jest otwarty w grze: widok odświeża się, gdy gra zapisuje.
    .server = Serwer jest uruchomiony: widok odświeża się, gdy serwer zapisuje świat.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = Tu odradza się { $who }
world_map-3d-respawn-someone = Tu jest czyjś punkt odrodzenia (nazwa gracza nieznana)
world_map-3d-loot = Jeszcze nikt tego nie otwierał: gra włoży łup przy otwarciu.
world_map-3d-empty-inside = W środku pusto
world_map-3d-more = …i jeszcze { $n }
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] chunk
        [few] chunki
       *[many] chunków
    }, { $faces } { $faces ->
        [one] ściana
        [few] ściany
       *[many] ścian
    }, { $pictures } { $pictures ->
        [one] tekstura
        [few] tekstury
       *[many] tekstur
    }, { $size } na karcie graficznej, zbudowano w { $ms } ms

world_map-3d-trader-right = Prawy przycisk — zobacz oferty
