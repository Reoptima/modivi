# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Szukaj
    .tip = Znajdź cokolwiek: stronę, moda albo jego ustawienie ({ $keys })
search-hint = Czego szukasz? Strony, moda albo ustawienia
search-start = Na przykład: „tnie”, „Sodium”, „mgła” albo „cofnij”.
search-nothing = Nic nie znaleziono. Spróbuj innego słowa — albo poszukaj na Modrinth.
search-reading = Czytam ustawienia modów…
search-layout = Chyba był włączony inny układ klawiatury. Szukam „{ $query }”.
search-group-places = Strony i akcje
search-group-items = Zainstalowane
search-more = Jeszcze { $n } — pokaż
search-modrinth = Szukaj „{ $query }” na Modrinth
    .sub = Nowe mody do twojej gry
search-keys-pick = wybierz
search-keys-open = otwórz
search-keys-close = zamknij
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Paczka zasobów
    [shader] Shader
    [datapack] Paczka danych
    [plugin] Plugin
    [library] Biblioteka
   *[mod] Mod
}
search-off = wyłączony
search-on-value = wł.
search-off-value = wył.

## Where each place is in the window: under its name

search-spot-menu = Menu
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Moja gra: czy można grać
    .words = główna start sprawdzanie problemy błędy napraw wszystko gotowe światy czy mogę grać
search-go-mods = Moje mody
    .words = modpack lista zainstalowane włącz wyłącz usuń skasuj biblioteki pomocnicy
search-go-updates = Aktualizacje
    .words = zaktualizuj wszystko nowe wersje nieaktualne { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Wyłączone mody
    .words = wyłączyłem nie działają
search-go-packs = { pages-tab-packs }
    .words = tekstury texture packi resource packi obrazki dźwięki
search-go-shaders = { pages-tab-shaders }
    .words = cienie światło grafika ładnie Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapacki światy
search-go-catalog = { main-nav-catalog }
    .words = nowe mody katalog pobierz zainstaluj dodaj Modrinth paczki zasobów shadery
search-go-crashes = { main-nav-crashes }
    .words = wywala crash zamyka się nie uruchamia się nie odpala błąd zepsute
search-go-more = { main-nav-more }
    .words = inne reszta menu
search-go-upgrade = { pages-tab-upgrade }
    .words = zaktualizuj grę zmień wersję Minecraft
search-go-speed = { speed-title }
    .words = lag laguje wolno przycina tnie fps przyspieszyć wydajność optymalizacja zasięg renderowania Sodium Lithium pamięć RAM
search-go-keys = { keys-title }
    .words = sterowanie skróty przyciski konflikt ten sam klawisz dwie akcje zmień klawisz
search-go-server = { more-server }
    .words = serwer gra wieloosobowa dołącz połącz czy wpuści mody serwera
search-go-own-server = { own_server-title }
    .words = własny serwer mój serwer folder serwera server.properties eula mody serwera synchronizuj synchronizacja Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = daj wyślij zapisz plik mrpack obrazek Wi-Fi eksport lista modów
search-go-take = Weź cudzy modpack
    .words = odbierz przyjmij importuj otwórz plik mrpack obrazek Wi-Fi znajomy
search-go-world = { world_share-title }
    .words = udostępnij świat wyślij świat zapisz świat mapa kolega
search-go-history = { history-title }
    .words = historia zmian cofnij przywróć wróć kopia zapasowa backup co się zmieniło
search-go-cleaning = { space-title }
    .words = miejsce na dysku zwolnij wyczyść usuń stare kopie logi raporty cache
search-go-access = { access-title }
    .words = ułatwienia dostępu dostępność duży tekst czcionka mała słabo widać kontrast wysoki kontrast narrator czytnik ekranu NVDA animacja ruch powiadomienia komunikaty
search-go-settings = Ustawienia Modivi
    .words = opcje program beta wersje
search-go-memory = { setup-memory-title }
    .words = RAM gigabajty brak pamięci przydziel
search-go-language = Język
    .words = język okna tłumaczenie polski angielski
search-go-update = Wersja i aktualizacje Modivi
    .words = zaktualizuj Modivi sprawdź aktualizacje wersja numer wersji jaka wersja beta nowa
search-go-playful = { setup-playful }
    .words = animacje animacja ruch wesoło żywe sprężynują iskierki znaczniki wyłącz animacje
search-go-festive = { setup-festive }
    .words = święta nowy rok zima śnieg boże narodzenie usuń śnieg wyłącz śnieg
search-go-card = { setup-card-title }
    .words = karta graficzna grafika gpu nvidia geforce rtx intel amd radeon 3d płynniej bateria
search-go-parts = { setup-parts }
    .words = pobieranie pobierać wolno zawiesza stoi przerywa nie pobiera w częściach
search-go-folder = { more-folder }
    .words = otwórz folder .minecraft eksplorator pliki
search-go-tune = { settings-all-title }
    .words = configi config opcje modów ustawienia shaderów
search-go-tour = { setup-tour-title }
    .words = pomoc jak używać wskazówki gdzie jest
search-go-play = Graj
    .words = uruchom grę start launcher zacznij
search-go-check = Sprawdź ponownie
    .words = sprawdź jeszcze raz odśwież sprawdź mody
search-go-quiz = { quiz-title }
    .words = ankieta dobór dobierz co zainstalować zacznij grać z modami zestaw startowy Fabric NeoForge loader mody dla znajomych shadery mapa
search-go-tips = { tour-tips }
    .words = wskazówki pomoc samouczek przewodnik spacer grupy więcej świat mapa
search-go-news = { tour-news }
    .words = co nowego artykuł możliwości zdjęcia ekranu wersja o programie
search-go-support = { support-title }
    .words = wesprzeć pomóc gwiazdka gwiazda github link opowiedzieć dotacja darowizna ko-fi kofi patreon pomysł zaproponuj opinia
search-go-game = Wybierz grę
    .words = wersja gry instalacja launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = AI sztuczna inteligencja claude chatgpt codex mcp połączyć
search-go-wait = { setup-wait-title }
    .words = czekać czekanie sekundy licznik odliczanie usunąć od razu przycisk nie czekaj

search-at-tip = Wpisz @ i nazwę moda, aby szukać tylko w nim.
search-no-mod = Nie ma zainstalowanego moda o nazwie „{ $name }”.
search-mod-nothing = W tym modzie nic nie znaleziono. Spróbuj innego słowa.
