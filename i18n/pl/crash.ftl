crash-what-block = blok

crash-what-mob = stworzenie

crash-what-item = przedmiot

crash-what-picture = obrazek

crash-when = { $day } { $month ->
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
    }, { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = Komputerowi zabrakło [pamięci RAM](term-ram) i [Java](term-java) musiała się zatrzymać. Przed grą zamknij przeglądarkę i inne ciężkie programy.

crash-pc-memory-too-much = Komputerowi zabrakło [pamięci RAM](term-ram) i [Java](term-java) musiała się zatrzymać. Przed grą zamknij przeglądarkę i inne ciężkie programy. A poza tym grze przydzielono za dużo: { $now } GB z { $pc } GB komputera. Lepiej zostawić jej { $give } GB.

crash-memory-give = Grze zabrakło [pamięci](term-game-memory): mogła brać do { $now } GB. Daj jej { $give } GB — w komputerze jest { $pc } GB, innym programom wystarczy.

crash-memory-max = Grze zabrakło [pamięci](term-game-memory), a dać jej więcej niż { $now } GB się nie da: w komputerze jest tylko { $pc } GB. Pomogą mniejszy zasięg renderowania w ustawieniach gry albo mniej modów.

crash-memory-launcher = Grze zabrakło [pamięci](term-game-memory). Daj jej więcej: w launcherze Minecraft otwórz „Instalacje”, wybierz swoją wersję, naciśnij „Więcej opcji” i w polu „[Argumenty JVM](term-jvm-args)” zwiększ liczbę po -Xmx (-Xmx6G to 6 GB).

crash-memory-launcher-had = Grze zabrakło [pamięci](term-game-memory) (było do { $mb } MB). Daj jej więcej: w launcherze Minecraft otwórz „Instalacje”, wybierz swoją wersję, naciśnij „Więcej opcji” i w polu „[Argumenty JVM](term-jvm-args)” zwiększ liczbę po -Xmx (-Xmx6G to 6 GB).

crash-memory-other = Grze zabrakło [pamięci](term-game-memory). Daj jej więcej: otwórz w programie { $launcher } ustawienia tej instancji i zwiększ tam pamięć.

crash-memory-other-had = Grze zabrakło [pamięci](term-game-memory) (było do { $mb } MB). Daj jej więcej: otwórz w programie { $launcher } ustawienia tej instancji i zwiększ tam pamięć.

crash-java-mod = „{ $name }” jest zrobiony dla nowszej wersji Minecraft: wymaga wersji [Java](term-java) { $need }, a gra działa na wersji Java { $have }. Zainstaluj jego wersję dla swojej gry.

crash-java-some = Jakiś mod jest zrobiony dla nowszej wersji Minecraft: wymaga wersji [Java](term-java) { $need }, a gra działa na wersji Java { $have }. Zainstaluj mody dla swojej wersji gry.

crash-java-newer = Jakiś mod jest zrobiony dla nowszej wersji Minecraft niż twoja. Zainstaluj mody dla swojej wersji gry.

crash-missing-in-game = { $who ->
        [named] „{ $name }”
       *[some] Jakiś mod
    } szuka w samej grze czegoś, czego w niej nie ma: jest zrobiony dla innej wersji Minecraft. Zainstaluj jego wersję dla swojej gry.

crash-missing-in-mod = { $who ->
        [named] „{ $name }”
       *[some] Jakiś mod
    } szuka w „{ $owner }” czegoś, czego tam nie ma: ich wersje do siebie nie pasują. Zaktualizuj oba — albo przywróć poprzednią wersję „{ $owner }”, jeśli był niedawno aktualizowany.

crash-missing-mod = { $who ->
        [named] „{ $name }”
       *[some] Jakiś mod
    } szuka części innego moda ({ $part }), a jej nie ma. Pewnie potrzebny jest jeszcze jeden mod: na stronie moda jest napisane, czego wymaga.

crash-mixin = „{ $name }” nie mógł wbudować swojego kodu w grę. Tak bywa, gdy mod jest zrobiony dla innej wersji Minecraft albo przeszkadza innemu modowi. Zaktualizuj go — albo wyłącz.

crash-loading = Mod „{ $name }” się nie wczytał i gra się zatrzymała. Tak bywa, gdy jest zrobiony dla innej wersji Minecraft albo ma w sobie błąd. Zaktualizuj go — albo wyłącz.

crash-disk-full = Na dysku skończyło się miejsce i gra nie mogła zapisać pliku. Zwolnij miejsce: w sekcji „{ space-title }” widać, co zajmuje najwięcej.

crash-gpu = Gra działała na słabszej karcie graficznej „{ $used }”, chociaż w komputerze jest mocniejsza — „{ $better }”. { $os ->
    [windows] Włącz ją dla Minecraft: w ustawieniach grafiki Windows naciśnij „{ $browse }”, { $java ->
            [found] wybierz Java gry (ścieżkę można skopiować przyciskiem)
           *[unknown] wybierz plik javaw.exe, którym uruchamia się grę
        } i ustaw „{ $high }”.
    [macos] Żeby gra działała na mocniejszej, wyłącz automatyczne przełączanie grafiki w ustawieniach baterii macOS.
   *[other] Uruchom grę na mocniejszej: wiele launcherów ma do tego ustawienie, a bez niego pomaga zmienna środowiskowa DRI_PRIME=1 (z kartą NVIDIA — polecenie prime-run).
}
crash-browse = Przeglądaj
crash-high-performance = Wysoka wydajność

crash-driver = Zepsuł się sterownik karty graficznej, a nie sama gra. Najczęściej pomaga zainstalowanie świeżego sterownika ze strony producenta karty.

crash-driver-vendor = Zepsuł się sterownik karty graficznej, a nie sama gra. Najczęściej pomaga zainstalowanie świeżego sterownika ze strony { $vendor }.

crash-maximum = { $rule } lub starsza
crash-fabric-missing = Brakowało wtedy { $target } dla { $owner }.
crash-fabric-conflict = { $owner } nie działa z { $target }. Zainstalowana była wersja { $found }.
crash-fabric-version = { $owner } wymagał { $target }. Zainstalowana była wersja { $found }.
crash-fabric-unknown = { $name } — brak potwierdzonej aktywnej wersji
crash-fabric-now = Teraz w grze · { $list }
crash-startup = Loader modów odmówił uruchomienia gry: brakuje jakichś modów albo nie pasują do siebie. Zajrzyj na stronę „Moja gra” — pewnie jest tam już przycisk, który to naprawi.

crash-shaders-not-it = Shadery nie mają z tym nic wspólnego: gra crashowała i z nimi, i bez nich.

crash-shaders-on = W czasie crasha były włączone shadery { $names }.

crash-shaders-try = W czasie crasha były włączone shadery { $names }. Spróbuj innego shadera albo zagraj bez shaderów — jeśli crash zniknie, to przez nie.

crash-suspect-gone = „{ $name }” został od tamtej pory schowany. Jeśli crash się nie powtarza — to znaczy, że chodziło o niego.

crash-suspect-updated = „{ $name }” od tamtej pory się zaktualizował (było { $then }, jest { $now }) — możliwe, że błąd już naprawiono.

crash-suspect-off = Wyłącz „{ $name }” i powtórz te same czynności w grze. Potem włącz mod ponownie i porównaj wynik.

crash-suspect-several = Z raportu nie widać, który z tych modów jest winny. Sprawdzaj je po jednym, zacznij od „{ $name }”: wyłącz go, powtórz te same czynności w grze i włącz go z powrotem. Jeśli bez któregoś moda crash się nie pojawia, najpewniej chodzi o niego.

crash-no-suspect = Z raportu nie widać, który mod jest winny. Jeśli crash się powtarza — otwórz raport i pokaż go temu, kto składał mody, albo autorowi moda.

crash-only-engine = W błędzie widać tylko mody, przez które przechodzi prawie wszystko — one same rzadko są winne. Jeśli crash się powtarza, pokaż raport autorowi jednego z nich.

crash-pack = Możesz też na jakiś czas wyłączyć paczkę zasobów „{ $name }”: zmienia to, na czym gra się zepsuła.
