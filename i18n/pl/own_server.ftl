# Texts of src/own_server/: «Własny serwer», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client («klient»), its mods the client pack
# («paczka klienta»); a mod is client-side, server-side or needed on both (Modrinth's «Klient», «Serwer»,
# «Klient i serwer»).
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

# The page's name: «Więcej», Ctrl+K and «Udostępnij paczkę klienta» take it from here.
own_server-title = Własny serwer
own_server-about = Serwer w folderze na tym komputerze: Modivi porówna jego mody z paczką klienta i pomoże je zsynchronizować.
own_server-empty = Pokaż Modivi folder swojego serwera
    .text = Znajdziesz tam [server.properties](term-properties), folder mods i plik startowy. Modivi zapisze wyniki w folderze modivi, bez uruchamiania serwera.
own_server-add-first = Wybierz folder serwera
own_server-add = Dodaj serwer
    .tip = Wybierz jeszcze jeden folder serwera
own_server-forget = Usuń z listy
    .tip = Serwer zniknie tylko z tej listy. Jego folder i pliki zostaną takie, jakie były.
# The title of the system's window for picking a folder.
own_server-pick = Gdzie leży twój serwer?
own_server-reading = Czytam folder serwera…
own_server-checking = Sprawdzam mody serwera…
# $folder: the folder's path.
own_server-gone = W folderze { $folder } nie ma już serwera: folder został przeniesiony albo usunięty.

## What a picked folder is
own_server-is-game = To folder gry, a nie serwera
    .text = W { $folder } leżą pliki klienta. Dla serwera wybierz folder, w którym leży [server.properties](term-properties).
own_server-as-game = Otwórz jako grę
own_server-not-server = Tu nie ma serwera
    .text = W { $folder } nie ma ani [server.properties](term-properties), ani plików, które tworzy serwer. Wybierz folder, z którego uruchamia się serwer.
own_server-both = Tu jest i gra, i serwer
    .text = W { $folder } leżą pliki klienta i serwera. Otworzyć ten folder jako serwer?
    .ok = Otwórz jako serwer

## The server's card
own_server-on = Uruchomiony
own_server-off = Wyłączony
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } bez modów
own_server-runs-unknown = { $engine } · nie udało się ustalić wersji gry
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = Serwer nie ma [loadera modów](term-loader): mody zostaną w folderze i nie będą działać.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Serwer odpowiada pod [{ $address }](term-address): graczy { $online } z { $max }
    .note = Dopóki serwer jest uruchomiony, Modivi nie zmienia jego plików. Oglądać i porównywać można.
own_server-held = Serwer jest uruchomiony: jego pliki są zajęte
own_server-silent = Pod [{ $address }](term-address) nikt nie odpowiada: serwer jest wyłączony
own_server-eula-none = Serwer nigdy jeszcze nie był uruchamiany. Przy pierwszym uruchomieniu stworzy plik eula.txt i od razu się zatrzyma: tak prosi o zaakceptowanie [EULA](term-eula).
own_server-eula-false = Serwer nie ruszy, dopóki w eula.txt nie będzie napisane eula=true: w ten sposób akceptuje się [EULA](term-eula). Przeczytaj umowę i, jeśli się zgadzasz, zmień to sam: Modivi nie zgadza się za ciebie.
own_server-eula-read = Przeczytaj EULA
own_server-eula-open = Otwórz eula.txt
    .tip = Plik otworzy się w programie do tekstu: zmień tam false na true i zapisz
own_server-again = { common-check-again }
    .tip = Przeczytaj folder serwera jeszcze raz i zapytaj, czy jest uruchomiony
own_server-world = Otwórz świat
    .tip = Mapa świata tego serwera, jego gracze i ich postępy. Świat można tu tylko oglądać: Modivi niczego w nim nie zmienia.
own_server-folder = Otwórz folder
own_server-history = { history-title }
    .tip = Co Modivi zmienił na tym serwerze. Każdą zmianę można cofnąć.
# $n: how many problems.
own_server-problems = Co przeszkadza serwerowi ({ $n })

## The server against the player's game, the client
own_server-verdict-in = [Paczka klienta](term-client-pack) zgadza się z serwerem: gracze będą mogli z nią wejść
# $n: how many mods.
own_server-verdict-maybe = Mody są te same, ale { $n } { $n ->
        [one] mod ma
        [few] mody mają
       *[many] modów ma
    } inną wersję: serwer może nie wpuścić graczy
own_server-verdict-out = Z tą [paczką klienta](term-client-pack) nie da się wejść na serwer
own_server-verdict-game = Serwer ma inną wersję gry albo inny [loader modów](term-loader)
own_server-count-not-on-server = Na serwerze brakuje { $n } { $n ->
        [one] moda
        [few] modów
       *[many] modów
    } z paczki klienta
own_server-count-not-mine = W paczce klienta brakuje { $n } { $n ->
        [one] moda
        [few] modów
       *[many] modów
    } z serwera
own_server-count-other = { $n } { $n ->
        [one] mod ma
        [few] mody mają
       *[many] modów ma
    } inną wersję
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = Paczka klienta — mody twojej gry { $game }
own_server-asking-modrinth = Jeszcze pytam Modrinth, które mody są [tylko dla klienta](term-client-mod), a które [tylko dla serwera](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = Serwer ma { $server }, a klient { $mine }. Najpierw potrzebna jest jedna wersja gry i jeden [loader modów](term-loader): mody do innej wersji tam nie ruszą.
# $engine: the server's loader.
own_server-loader-where = Modivi nie zmienia loadera serwera. Instaluje się go instalatorem dla serwera ze strony { $engine }.
own_server-loader-none = Serwer nie ma [loadera modów](term-loader). Instaluje się go instalatorem dla serwera, na przykład ze strony Fabric. Modivi go nie rusza.
own_server-to-server = Synchronizuj z klientem
    .tip = Zainstaluj na serwerze mody z paczki klienta, których potrzebuje serwer, zamień inne wersje na swoje i usuń mody tylko dla klienta. Najpierw pokażę listę z ptaszkami.
    .ok = Synchronizuj
    .note = Będę zmieniać w folderze serwera „{ $name }”. Wszystko, co zostanie zastąpione albo usunięte, trafi do kopii: cofniesz to w „{ history-title }” tego serwera.
own_server-to-game = Weź z serwera
    .tip = Zainstaluj w kliencie mody z serwera, których w nim nie ma, i ich nowsze wersje. Najpierw pokażę listę z ptaszkami.
    .ok = Weź
    .note = Wezmę mody z folderu serwera „{ $name }” i wrzucę je do twojej gry. Cofniesz to w „{ history-title }”.
own_server-share = Udostępnij paczkę klienta
    .tip = Oddaj graczom paczkę klienta plikiem, obrazkiem albo przez Wi-Fi. Jeśli zgadza się z serwerem, można z nią wejść.
own_server-nothing = Nie ma czego zmieniać: wszystko już się zgadza
# A batch for a server that is running. $name: the server's folder.
own_server-running = Serwer „{ $name }” jest uruchomiony
    .ok = { own_server-again }
    .note = Dopóki serwer jest uruchomiony, mody się nie zmienia: serwer je trzyma, a nowe zadziałałyby dopiero po ponownym uruchomieniu. Zatrzymaj serwer, a potem kliknij „{ own_server-again }”.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Klient i serwer ({ $n })
    .text = Te mody są potrzebne i w [kliencie](term-client), i na serwerze, w tych samych wersjach: inaczej serwer nie wpuści gracza.
own_server-group-server = Mody tylko dla serwera ({ $n })
    .text = [Mody tylko dla serwera](term-server-mod) działają tylko na serwerze: w kliencie ich nie ma i tak ma być.
own_server-group-game = Mody tylko dla klienta ({ $n })
    .text = [Mody tylko dla klienta](term-client-mod) działają tylko w grze: serwer ich nie potrzebuje.
own_server-group-unknown = Strona nieznana ({ $n })
    .text = Modrinth nie zna tych modów, a same mody nie podają swojej [strony](term-side). Zdecyduj sam.
own_server-group-notes = Tylko do wiadomości ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: w kliencie { $mine }, na serwerze { $theirs }
own_server-row-not-on-server = { $name } — nie ma na serwerze
own_server-row-not-mine = { $name } — nie ma w kliencie
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Takie same ({ $n }): { $names }
own_server-row-extra = { $name } — [mod tylko dla klienta](term-client-mod) na serwerze: może przeszkodzić w jego uruchomieniu
own_server-row-skipped = { $name } — [mod tylko dla klienta](term-client-mod) na serwerze: serwer go nie wczytuje, można go usunąć
own_server-row-unsure-mine = { $name } — jest w kliencie, nie ma na serwerze
own_server-row-unsure-theirs = { $name } — jest na serwerze, nie ma w kliencie

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Zainstaluj na serwerze
own_server-group-swap = Na serwerze jest inna wersja — zainstaluj z klienta
own_server-group-extra = Mody tylko dla klienta — usuń z serwera
own_server-group-out = Są tylko na serwerze, a potrzebne też klientowi — usuń z serwera
own_server-group-unsure = Strona nieznana — zainstaluj na serwerze
own_server-group-take = Zainstaluj w kliencie
own_server-group-newer = Na serwerze nowsze
own_server-group-unsure-game = Strona nieznana — zainstaluj w kliencie
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: z { $from } na { $to }{ $newer ->
        [theirs] {" "}(na serwerze nowsza)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: z { $from } na { $to }
own_server-line-out = { $name }
# Under «Co zostanie bez zmian» of the window.
own_server-kept = { $name } — mod tylko dla serwera, zostaje

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Pluginy ({ $n })
own_server-plugins-none = Folder plugins jest jeszcze pusty.
own_server-plugins-update-all = Zaktualizuj wszystkie ({ $n })
    .tip = Nowe wersje z Modrinth dla tego serwera. Najpierw pokażę, co w nich nowego.
# The tip of a plugin's switch.
own_server-plugin-is-on = Plugin jest włączony. Wyłączony zostaje w folderze, serwer po prostu go nie ładuje.
own_server-plugin-is-off = Plugin jest wyłączony. Włącz go, a serwer załaduje go przy następnym starcie.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = tylko dla Paper
own_server-plugin-not-on-modrinth = nie ma na Modrinth
own_server-plugin-settings = Ustawienia
# $version: the new version.
own_server-plugin-update = Zaktualizuj do { $version }
own_server-settings = Ustawienia serwera
    .tip = Właściwości serwera (server.properties) i inne pliki jego ustawień — w tym samym oknie co ustawienia modów
    .mods = Właściwości serwera (server.properties) i ustawienia jego modów z folderu config — w tym samym oknie co ustawienia modów gry
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = to nie jest plugin
own_server-plugin-is-mod = to mod, a nie plugin: Paper i Spigot nie uruchamiają modów
own_server-plugin-broken = nie da się odczytać jego plugin.yml
# $file: the file; $why: one of the three above.
own_server-plugin-bad = W folderze plugins leży „{ $file }”: { $why }. Pewnie jest tam niepotrzebny.
own_server-plugin-twice = Plugin „{ $name }” leży tam dwa razy. Serwer załaduje tylko jeden — lepiej wyjąć stary z folderu.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = Plugin „{ $name }” potrzebuje pluginu „{ $dep }”, a go nie ma. Bez niego „{ $name }” się nie uruchomi.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = „{ $name }” jest zrobiony dla Minecraft { $api } i nowszych, a serwer to { $mc }. Serwer go nie załaduje.
own_server-plugin-paper-only = „{ $name }” działa tylko na Paper, a ten serwer to Spigot.
