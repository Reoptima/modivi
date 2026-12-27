versions-title = Wersje „{ $name }”

versions-hint = Kliknij wersję, żeby zobaczyć, co w niej nowego. Jeśli nowa się psuje, możesz wrócić do poprzedniej.
    .new = Kliknij wersję, żeby zobaczyć, co w niej nowego. „Polecam” to ta, którą wstawia przycisk „{ catalog-install }”.

versions-changes = Zmiany w { $version }
versions-author = Z notatek autora
versions-pending = Przed zamianą Modivi sprawdzi plik i włączone mody.
versions-choose = Wybierz { $version }…
versions-loading = Sprawdzam, jakie są wersje…

versions-failed = Nie udało się: { $error }

versions-none = Na Modrinth nie ma wersji dla twojej gry.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Niektóre mody mogą nie działać ze starszą wersją, nawet jeśli kontrola nie wykryje problemów.
versions-unknown-file = Nie udało się sprawdzić „{ $name }” w Modrinth. Bez tej kontroli nie można zastąpić moda.
versions-unchecked = Nie udało się potwierdzić zgodności. Sprawdź połączenie z Modrinth, wersję gry, wariant moda i kanał aktualizacji. Plik pozostał bez zmian.
versions-changed = Gra lub pliki się zmieniły. Sprawdź ponownie i jeszcze raz wybierz wersję.
versions-requires = { $what ->
        [version] „{ $name }” wymaga moda „{ $mod }” dokładnie w wersji { $version }.
        [other] „{ $name }” wymaga określonej wersji moda „{ $mod }”. Nie udało się ustalić której.
        [mod] „{ $name }” wymaga moda „{ $mod }”, a nie ma go wśród włączonych.
       *[nothing] „{ $name }” wymaga jeszcze jednego moda z Modrinth. Nie udało się ustalić jego nazwy.
    }

versions-newer = Nowsze od twojej · { $n }

versions-now = Zainstalowana teraz

versions-older = Starsze

versions-beta = beta
    .tip = Wersja próbna: autor jeszcze ją sprawdza, może mieć błędy.

versions-alpha = alfa
    .tip = Wczesna wersja próbna: autor dopiero zaczął ją sprawdzać, często może mieć błędy.

versions-row = { $version }{ $tag }, { $date }

versions-brings = Co nowego, jeśli zaktualizujesz do { $version }

versions-takes = Co zniknie, jeśli wrócisz do { $version }

versions-own = Co nowego w { $version }

versions-is-now = Ta wersja jest teraz zainstalowana

versions-update = Zaktualizuj do { $version }

versions-back = Wróć do { $version }…
    .tip = Ta zainstalowana teraz trafi do kopii zapasowej, możesz ją przywrócić w „{ history-title }”

versions-pin = Przypnij, żeby „Zaktualizuj wszystko” jej nie ruszało

versions-all = Do twojej gry

versions-variants = { $n } { $n ->
        [one] wariant
        [few] warianty
       *[many] wariantów
    }

versions-advised = polecam

versions-variant = Wariant
    .pick = Ta wersja ma kilka plików. Wybierz, który zainstalować: Modivi nie wie, którego potrzebujesz.
    .switch = Zainstaluj wariant „{ $variant }”

versions-install = Zainstaluj tę wersję

versions-hold = Nie aktualizuj automatycznie
    .tip = { care-pin-tip } { care-pin-update-tip }
