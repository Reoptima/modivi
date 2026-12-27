# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Ustawienia „{ $name }”
settings-mod-about = Te same ustawienia, co w samym modzie. Wszystko zapisane można cofnąć w oknie „{ history-title }”.
settings-server-about = Pliki ustawień na serwerze. Wszystko zapisane można cofnąć w oknie „{ history-title }” tego serwera.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Pliki ustawień serwera i jego modów. Zepsute są na górze: przez nie serwer może się nie uruchomić. Wszystko zapisane można cofnąć w oknie „{ history-title }” tego serwera.
settings-shader-title = Shader „{ $name }”
settings-shader-about = Te same ustawienia, co w Iris. Zadziałają, gdy gra uruchomi się z tym shaderem.
settings-all-title = Ustawienia modów
settings-all-about = Pliki ustawień wszystkich modów i shadery. Zepsute są na górze: przez nie gra może się nie uruchomić.
settings-search = Znajdź ustawienie
settings-loading = Czytam ustawienia…
settings-save = Zapisz
    .tip = Najpierw pokaże, co się zmieni. Stary plik trafi do kopii zapasowej i można go przywrócić.
settings-undo = Cofnij zmiany
    .tip = Przywrócić wszystko tak, jak jest teraz w pliku
settings-undo-ask = Cofnąć zmiany?
    .text = Wszystko będzie znowu tak, jak jest teraz w pliku.
    .stay = Zostaw
settings-changed = { $n ->
        [one] Zmieniono { $n } ustawienie, jeszcze niezapisane
        [few] Zmieniono { $n } ustawienia, jeszcze niezapisane
       *[many] Zmieniono { $n } ustawień, jeszcze niezapisane
    }
settings-changed-some = Są zmiany, jeszcze niezapisane
settings-defaults = Reset
    .tip = Ustawić wszystkie ustawienia shadera tak, jak zaplanował jego autor

settings-leave = Zapisać zmiany?
    .text = Ustawienia są zmienione, ale jeszcze niezapisane.
settings-leave-drop = Nie zapisuj
settings-leave-stay = Zostań

settings-check = Sprawdź, co się zmieni
    .text = Wszystko się zgadza? Jeśli coś przesunęło się przypadkiem, kliknij obok „Przywróć”.
settings-check-warn = Jeśli wartość nie pasuje, mod lub shader może się zepsuć, a gra może się nie uruchomić. Wtedy można to cofnąć w oknie „{ history-title }”.
settings-check-wait = Poczekaj kilka sekund i przejrzyj listę: może coś zmieniło się przypadkiem
settings-check-back = Wróć do ustawień
    .tip = Na razie nic nie zapisuj
settings-check-keep = Przywróć
    .tip = Zostaw tak, jak było: { $value }
settings-check-new = Nowe ustawienie: { $value }
settings-check-gone = Usunięte z pliku, było: { $value }
settings-check-text-only = Zmieniono tekst w pliku „{ $file }”.

settings-none = Ten mod nie ma plików ustawień, które Modivi umie zmieniać.
settings-nothing-found = Nic nie znaleziono.
settings-key-tip = W pliku: { $key }
settings-tip-range = Można od { $from } do { $to }
settings-tip-default = Domyślnie: { $value }
settings-default = Domyślnie
    .tip = Przywrócić to, co przewidział mod: { $value }
settings-on = wł.
settings-off = wył.
settings-more = Pokaż jeszcze { $n }
settings-as-text = Jako tekst
    .tip = Pokazać cały plik tak, jak jest zapisany, i poprawić go ręcznie
settings-as-list = Jako lista
settings-file-gone = Tego pliku jeszcze nie ma: mod zapisze go od nowa, gdy gra się uruchomi.
settings-locked = Modivi nie zmienia tego pliku: litery są w nim zapisane po staremu i zepsułyby się przy zapisie.
settings-only-lists = Tu są tylko listy. Można je poprawić, otwierając plik jako tekst.
settings-not-sure = Modivi nie do końca rozumie ten plik: można go zmienić tylko jako tekst, a Modivi nie sprawdzi w nim błędów.
settings-text-ok = Brak błędów
settings-text-bad = Błąd w wierszu { $line }: { $why }.

settings-broken-title = Ten plik jest zepsuty
settings-broken-text = Błąd w wierszu { $line }: { $why }. Dopóki plik jest taki, gra może się nie uruchomić.
settings-back-good = Przywróć jak było
    .tip = Wstawić ostatnią dobrą kopię tego pliku — Modivi sam je zachowuje
settings-reset = Resetuj
    .tip = Przenieść plik do kopii zapasowej: mod zapisze go od nowa, tak jak trzeba, gdy gra się uruchomi.
settings-mend = Popraw ręcznie

settings-why-empty = plik jest pusty
settings-why-cut = plik urywa się za wcześnie, brakuje nawiasu zamykającego
settings-why-quote = nie zamknięto cudzysłowu
settings-why-comment = nie zamknięto komentarza
settings-why-colon = po nazwie ustawienia brakuje dwukropka
settings-why-comma = między ustawieniami brakuje przecinka
settings-why-extra = po końcu pliku jest coś zbędnego
settings-why-odd = jest tu coś niezrozumiałego

settings-shader-none = Ten shader nie ma własnych ustawień.
settings-shader-main = Główne
settings-shader-profile = Profil
    .tip = Gotowe zestawy ustawień od autora shadera: od najszybszych do najpiękniejszych
settings-shader-own = Własny

# In place of the lists when there is nothing in them.
settings-all-empty = Nie ma jeszcze ustawień. Mody tworzą swoje pliki ustawień, gdy gra się z nimi uruchamia.
settings-all-broken = Zepsute
settings-all-mods = Mody
settings-all-shaders = Shadery
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Pliki serwera
settings-all-other = Inne pliki
    .text = Tych plików nie udało się po nazwie połączyć z modem.
settings-all-files = { $n ->
        [one] { $n } plik ustawień
        [few] { $n } pliki ustawień
       *[many] { $n } plików ustawień
    }
settings-all-broken-pill = zepsuty

settings-rejected = Ta wartość jest nieprawidłowa. Pozostawiam poprzednią.

## File navigation, sources and external changes
settings-unread = Nie można odczytać pliku. { $why }
settings-shader-new = Plik powstanie przy zapisie.
settings-invalid = Sprawdź wartość i format.
settings-source-mod = Plik językowy autora
settings-source-file = Komentarz w pliku
settings-source-key = Modivi utworzył nazwę z klucza.
settings-source = Źródło nazwy
settings-tip-text = Porada Modivi · Otwórz jako tekst, aby zobaczyć swoje zmiany w pliku.
settings-external = Plik zmienił się lub jest niedostępny. Szkic pozostaje w tym oknie.
settings-initial = Przy otwarciu
settings-on-disk = W pliku
settings-draft = Szkic
settings-compare = Porównaj wersje
settings-take-disk = Odrzuć moje zmiany w pliku
settings-keep-mine = Zastosuj moje wartości
settings-no-merge = Nie można bezpiecznie połączyć wartości. Skopiuj potrzebny tekst przed odrzuceniem szkicu.
settings-old-copy = Poprawna kopia może być starsza niż ostatnie zmiany. Sprawdź ją przed zamianą.
settings-files-changed = Zmienione pliki · { $n }
settings-files-tip = Wybierz pliki w następnym kroku. Pozostałe zmiany zostaną w edytorze.
