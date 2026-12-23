net-link-report = Zgłoś błąd

net-link-wiki = Wiki

net-link-donate = Wesprzyj autora

net-gb = { $gb } GB

net-gb-tenths = { $whole },{ $tenth } GB

net-installed = Zainstalowano: { $files }

net-dep-failed = {" "}(nie udało się zainstalować czegoś, co jest do tego potrzebne — { $error })
net-from-fabric = { $name } (ze strony Fabric)

net-already = Już zainstalowane

net-installed-unchecked = Zainstalowano: { $name }. Antywirus nie odpowiedział, więc tego pliku nie udało się sprawdzić.

net-backed-up = Przeniesiono do kopii zapasowej: { $name }

net-updated = Zaktualizowano: { $name }, wersja { $version }

net-disabled = Wyłączono: { $name }
net-enabled = Włączono: { $name }

net-restored = Przywrócono jak było: { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }

net-wrote = Zapisano ustawienia: { $file }

net-loader-updated = Zaktualizowano { $loader } do { $version }

net-launcher-switched = Launcher przełączony na Minecraft { $mc } ({ $loader } { $version })

net-memory-set = Teraz gra może używać do { $gb } GB pamięci

net-failed = awaria

net-loader-no-profile = nie dostałem opisu wersji od { $loader }

net-loader-by-hand = { $loader } instaluje się wyłącznie własnym instalatorem ze strony { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Nie udało się wstawić { $loader } do tej wersji: jej plik jest zbudowany inaczej niż plik instalatora i nie wiadomo, co można w nim zmienić. Nic w nim nie zmieniono. Zwykłą wersję obok doda instalator ze strony { $loader }.

net-no-launcher-profile = w launcherze nie ma profilu z wersją { $version }

net-no-version = na Modrinth nie ma wersji dla { $loader } { $mc }

net-no-version-plain = na Modrinth nie ma wersji dla gry { $mc } bez modów

net-no-version-any = na Modrinth nie ma wersji dla gry { $mc }

net-no-files = ta wersja nie ma plików

net-odd-path = dziwna ścieżka

net-suspicious-link = podejrzany link: { $url }

net-odd-name = dziwna nazwa pliku: { $file }

net-danger = antywirus znalazł zagrożenie w „{ $file }”, więc tego moda nie zainstalowano

net-github-wait = GitHub prosi, żeby poczekać minutę: za dużo wyszukiwań pod rząd

net-read-enough = odczytano wystarczająco dużo

net-no-ranges = serwer nie wysyła pliku we fragmentach

net-before-start = przed początkiem pliku

net-no-size = nieznany rozmiar

net-unreadable = nie udało się odczytać

net-file-failed = { $name }: { $why }
net-why-offline = zniknął internet. „Ponów” zacznie tam, gdzie przerwało.
net-why-broke = połączenie zerwało się trzy razy. „Ponów” zacznie tam, gdzie przerwało.
net-why-broke-parts = połączenie zerwało się trzy razy. „{ queue-parts }” zacznie tam, gdzie przerwało.
net-why-down = { $site } teraz nie odpowiada. Spróbuj za parę minut.
net-why-closed = { $site } nie wpuszcza z tej sieci.
net-why-gone = tego pliku nie ma już na { $site }.
net-why-spoilt = plik dwa razy przyszedł uszkodzony.
net-why-full = na dysku brakuje miejsca.
net-why-denied = brak uprawnień do zapisu w folderze gry.
net-why-locked = plik jest zajęty przez inny program — najpewniej grę albo launcher.
net-why-stopped = zatrzymano.
net-say-net = brak połączenia z { $site }. Sprawdź internet.
net-say-down = { $site } teraz nie odpowiada. Spróbuj za parę minut.
net-say-closed = { $site } nie wpuszcza z tej sieci.
net-say-busy = { $site } prosi, żeby poczekać minutę: za dużo zapytań naraz.
net-say-old = { $site } nie odpowiada już tej wersji Modivi. Zaktualizuj Modivi.
net-say-clock = nie da się sprawdzić, czy to { $site }: wygląda na to, że zegar komputera źle chodzi. Dziś pokazuje { $day }.{ $month }.{ $year }. Sprawdź datę i godzinę.
net-say-swapped = coś między Modivi a { $site } podmienia połączenie: najczęściej antywirus albo sieć w szkole lub w pracy. Spróbuj z innej sieci.
net-say-gone = na { $site } tego nie ma: może zostało usunięte.
net-say-odd = { $site } odpowiedział coś niezrozumiałego. Spróbuj trochę później.

net-install-made = W launcherze Minecraft jest nowa instalacja „{ $name }”
net-install-there = Instalacja „{ $name }” już jest w launcherze Minecraft
net-install-removed = Usunięto instalację „{ $name }”: jej folder jest w kopiach Modivi
net-install-gone = W launcherze Minecraft nie ma instalacji „{ $name }”
net-install-open = Najpierw zamknij grę w instalacji „{ $name }”
net-install-made-in = W { $launcher } jest nowa instalacja „{ $name }”
net-install-folder = Folder „{ $path }” jest już zajęty: nadaj instalacji inną nazwę
net-install-unsafe = Modivi nie usunie całego folderu „{ $path }”: to nie jest folder jednej gry. Usuń instalację w samym launcherze Minecraft, a folder uporządkuj sam

net-settings-stale = Ustawienia w pliku „{ $file }” się zmieniły. Niczego nie zmieniam. Otwórz ustawienia ponownie.

# Old queued settings write without the original fingerprint.
net-settings-legacy = Stare zadanie nie zawiera wersji początkowej. Otwórz ustawienia ponownie i powtórz zmianę.
