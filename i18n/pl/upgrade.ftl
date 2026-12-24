
upgrade-loading = Sprawdzam, jakie wersje gry wyszły…

upgrade-error = Nie udało się pobrać listy wersji: { $error }


upgrade-newest = Masz już najnowszą wersję gry ({ $version }) — nie ma czego sprawdzać.

upgrade-target = Nowa wersja:

upgrade-check = Sprawdź

upgrade-snapshots = pokazuj wersje testowe

upgrade-snapshots-tip = Snapshoty i wersje przedpremierowe: wychodzą przed prawdziwą wersją

upgrade-ok = Możesz przejść na { $version }

upgrade-ok-text = Dla { $out } { $out ->
        [one] moda
        [few] modów
       *[many] modów
    } są już wersje na nią{ $likely ->
        [0] {""}
        [one] , jeszcze jeden pewnie uruchomi się i tak
        [few] , pozostałe { $likely } pewnie uruchomią się i tak
       *[other] , pozostałe { $likely } pewnie uruchomi się i tak
    }.

# In place of it when there are no mods.
upgrade-ok-none = W tej grze nie ma modów, więc nie ma czego sprawdzać.
upgrade-wait = Na Minecraft { $version } nie wszystkie mody są gotowe

upgrade-wait-text = Wyszły już wersje dla { $out } z { $all }{ $likely ->
        [0] {""}
        [few] , jeszcze { $likely } pewnie uruchomią się i tak
       *[other] , jeszcze { $likely } pewnie uruchomi się i tak
    }. Mody, które na razie się nie uruchomią: { $wait }. Możesz poczekać — albo przejść bez nich, a ja je wyłączę.

upgrade-go-title = Przejdź na { $version }

upgrade-go-about = Zaktualizuję to, co już wyszło, wyłączę to, co tam się nie uruchomi, i przełączę launcher. Najpierw pokażę i zapytam; można to przywrócić jednym przyciskiem.

upgrade-go-no-loader = Dla { $version } nie ma jeszcze { $loader } — na razie nie można przejść.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Jednym przyciskiem Modivi przenosi tylko grę z Fabric lub Quilt, a ta nie ma loadera modów. Po prostu wybierz { $version } w launcherze.
upgrade-go-only-fabric-quilt = Jednym przyciskiem umiem przechodzić tylko z Fabric i Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Wygląda na to, że tę wersję gry ustawiano ręcznie. Sam jej nie przełączam: przepadłoby to, co do niej dodano. Instalator { $loader } doda w launcherze obok nową wersję, a ta zostanie.
upgrade-go-theirs = Wersję tej gry zmienia { $launcher } w ustawieniach instalacji. Mody na nową wersję zaktualizujesz potem tutaj. Nową obok też tworzy się tam.

upgrade-go-prism = Wersję tej instancji zmienia sam { $launcher }. Ale nową, z { $version } i twoimi modami, Modivi może zainstalować obok.
upgrade-go-beside = { beside-way }…
upgrade-go = Przejdź na { $version }…

upgrade-bar-tip = Zielone już wyszły, niebieskie pewnie się uruchomią, pomarańczowe na razie nie, szare — nie wiadomo

upgrade-library = biblioteka
upgrade-held = potrzebuje { $library }, a tego jeszcze nie ma

upgrade-version = wersja { $version }

upgrade-packs = Paczki zasobów: nowe wersje wyszły dla { $ok } z { $all } (paczki często działają i bez aktualizacji).

upgrade-shaders = Shadery: nowe wersje wyszły dla { $ok } z { $all } (shadery często działają i bez aktualizacji).

upgrade-ready-out = już wyszły
    .sub = są wersje na nią
    .about = Już wyszły: mają własne wersje na nową wersję gry

upgrade-ready-likely = pewnie
    .sub = uruchomią się i tak
    .about = Pewnie się uruchomią: autor nie zabronił nowych wersji, ale to nie jest pewne

upgrade-ready-not-yet = jeszcze nie
    .sub = na razie się nie uruchomią
    .about = Jeszcze nie wyszły: na razie się nie uruchomią, czekamy na nowe wersje

upgrade-ready-unknown = nieznane
    .sub = nie ma na Modrinth
    .about = Nieznane: nie ma ich na Modrinth — sprawdź na stronie autora

upgrade-switch = Przejść na Minecraft { $mc }?
    .ok = Przejdź na { $mc }

upgrade-switch-test = To testowa wersja gry: bywają w niej błędy, a mody do niej wychodzą rzadko.

upgrade-switch-worlds = W { $place } są rzeczy z modów, których dla { $mc } jeszcze nie ma. Nie wchodź tam w nowej wersji, dopóki te mody nie wyjdą, bo ich rzeczy znikną tam na zawsze.

upgrade-switch-up = Zaktualizuję
    .card = zaktualizuję
    .short = są wersje na nią
    .about = Pobiorę z Modrinth wersje zrobione dla { $mc }. Stare pliki trafią do kopii zapasowej.

upgrade-switch-keep = Zostawię
    .card = zostawię
    .short = pewnie się uruchomią
    .about = Tych modów nie ruszam — przy każdym jest napisane dlaczego. Pewnie uruchomią się i tak, ale nie ma pewności.

upgrade-switch-off = Wyłączę
    .card = wyłączę
    .short = na razie się nie uruchomią
    .about = Nowych wersji jeszcze nie ma, a stare nie uruchomią się w nowej grze. Pliki zostaną: włączysz je, gdy wyjdą. Jeśli odznaczysz pole, mod zostanie włączony — i gra z nim pewnie się nie uruchomi.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — potrzebuje { $library }, a tego jeszcze nie ma
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — nowy mod, bez niego nie działa: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Sprawdzone nie do końca, części pliku nie udało się odczytać z wyprzedzeniem: { $names }

upgrade-step-worlds =
    Skopiuję
    światy
    .tip = Przed przejściem zrobię kopie zaznaczonych światów. Jeśli choć jedna się nie uda, przejście się nie zacznie.
upgrade-step-loader =
    { $name } { $loader }
    dla { $mc }
    .tip = Zainstaluję loader modów dla nowej wersji i przełączę na niego twoją instalację w launcherze. Pamięć i inne jej ustawienia zostaną.

upgrade-step-mods =
    Zaktualizuję
    i wyłączę mody
    .tip = Nowe wersje pobiorę tylko z Modrinth i sprawdzę. Niczego nie usuwam: stare pliki trafią do kopii zapasowej, a wyłączone zostaną w folderze.

upgrade-step-play =
    „Graj” —
    launcher pobierze grę
    .tip = Samą grę { $mc } launcher pobierze, gdy naciśniesz „Graj”. To potrwa kilka minut.

upgrade-step-undo =
    Zmienisz zdanie —
    „Przywróć”
    .tip = Wszystko wróci jednym przyciskiem w oknie „{ history-title }”. Światy już otwarte w nowej wersji wrócą z kopii zrobionych przed przejściem.

upgrade-window-how = JAK TO BĘDZIE

upgrade-window-mods = CO SIĘ STANIE Z MODAMI


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
