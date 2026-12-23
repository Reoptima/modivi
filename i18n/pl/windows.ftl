

windows-undo = Przywróć

windows-tick-all = Zaznacz wszystko

windows-untick-all = Odznacz wszystko

windows-toast-done = Gotowe

windows-toast-done-n = Gotowe: { $n } { $n ->
        [one] zmiana
        [few] zmiany
       *[many] zmian
    }

windows-toast-failed = { $line } (wszystkich zmian: { $n })

windows-toast-cancel = Anuluj

windows-toast-undo-tip = Przywróć jak było: pliki czekają w kopii zapasowej

windows-toast-hide = Ukryj

windows-undo-title = Przywrócić jak było?

windows-undo-toast-note = Wszystko, co pojawiło się po tej zmianie, nie zostanie usunięte — trafi do kopii zapasowej.

windows-news = Co nowego:
windows-news-of = Co nowego: { $name }
windows-news-fold = Co nowego

windows-careful = Ostrożnie

windows-peek-waiting = Sprawdzam, czy coś się nie zepsuje po aktualizacji…

windows-peek-failed = Nie udało się sprawdzić, co się zepsuje: { $error }

windows-peek-fine = Sprawdzone: z tego, co piszą same mody, po aktualizacji nic się nie zepsuje.

windows-peek-breaks = Tak jest napisane w samych nowych wersjach: z tym, co masz zainstalowane, gra się nie uruchomi.

windows-peek-after = Po aktualizacji: { $problem }

windows-peek-update-too = Zaktualizuj też „{ $name }”

windows-peek-hold = Na razie nie aktualizuj „{ $name }”
    .tip = Odznaczę pole. Zaktualizujesz później, gdy wyjdą pasujące wersje pozostałych modów

windows-peek-unread = Nie udało się odczytać wszystkich nowych wersji: { $errors }

windows-kept = Zostawię bez zmian ({ $n })

windows-close-launcher = Wcześniej zamknij grę i launcher Minecraft.

windows-close-game = Gra jest teraz otwarta: wszystko trafi na miejsce, gdy ją zamkniesz. Jeśli coś pójdzie nie tak — wszystko można przywrócić w oknie „{ history-title }”.
windows-back-anytime = Jeśli coś pójdzie nie tak — wszystko można przywrócić w oknie „{ history-title }”.
windows-close-server = Wcześniej zatrzymaj serwer. Jeśli coś pójdzie nie tak — wszystko można przywrócić w oknie „{ history-title }” tego serwera.

windows-ok-count = { $ok } ({ $n })

windows-strange = { $n ->
    [one] Zainstalować moda spoza Modrinth?
   *[other] Zainstalować mody spoza Modrinth?
}
    .ok = Zainstaluj
    .wait = Poczekaj kilka sekund i przeczytaj, co tu jest napisane
    .text = Mod to program: w grze może robić na komputerze wszystko to, co każdy program. { $n ->
        [one] Ten plik nie jest z Modrinth i Modivi nie ma z czym go porównać:
       *[other] Te pliki nie są z Modrinth i Modivi nie ma z czym ich porównać:
    }
    .trust = { $n ->
        [one] Zainstaluj go
       *[other] Zainstaluj je
    } tylko wtedy, gdy ufasz osobie, od której { $n ->
        [one] pochodzi.
       *[other] pochodzą.
    }
    .antivirus = Przed instalacją antywirus sprawdzi każdy plik.
    .antivirus-off = Antywirus jest wyłączony albo go nie ma, więc nie sprawdzi plików.
    .antivirus-none = Na tym komputerze Modivi nie może sprawdzać plików antywirusem.

windows-danger = { $n ->
    [one] Antywirus znalazł niebezpiecznego moda
   *[other] Antywirus znalazł niebezpieczne mody
}
    .text = { $n ->
        [one] Antywirus sprawdził moda spoza Modrinth i znalazł w nim zagrożenie. Modivi go nie zainstalował:
       *[other] Antywirus sprawdził mody spoza Modrinth i znalazł w nich zagrożenie. Modivi ich nie zainstalował:
    }
    .advice = Lepiej nie bierz więcej plików od osoby, od której { $n ->
        [one] pochodzi ten plik, i nie otwieraj go samodzielnie.
       *[other] pochodzą te pliki, i nie otwieraj ich samodzielnie.
    }
    .ok = Rozumiem

windows-viewer-count = { $n } z { $all }

windows-viewer-next = Dalej
windows-toast-in = { $what } (w „{ $game }”)

windows-way-own = Jako osobna instalacja
    .tip = Własny folder: własne mody, ustawienia i światy. Twoja gra się nie zmienia.
windows-way-add = Dodaj do moich modów
    .tip = Mody paczki trafią obok twoich w „{ $game }”. Twoje mody zostaną.
windows-way-advice = polecam
windows-way-name = Nazwa
windows-way-folder = Folder
windows-way-other-folder = Inny folder…
windows-way-mine = Weź moje ustawienia gry: sterowanie, język, dźwięk i listę serwerów
windows-way-will = Co się stanie
windows-way-will-install = W launcherze Minecraft pojawi się instalacja „{ $name }” z własnym folderem gry.
windows-way-will-plain = Samą grę launcher pobierze przy pierwszym uruchomieniu.
windows-way-will-loader = Modivi wstawi tam { $loader } { $version } dla Minecraft { $mc }. Samą grę launcher pobierze przy pierwszym uruchomieniu.
windows-way-will-files = Do folderu { $n ->
    [one] trafi { $n } plik
    [few] trafią { $n } pliki
   *[many] trafi { $n } plików
} paczki.
windows-way-will-remove = Całą tę instalację można usunąć w „{ games-title }”: nic nie zostanie skasowane, folder trafi do kopii.
windows-way-line = •  { $line }
windows-way-what = Co wziąć: { $n } z { $total }
windows-way-launcher = Zamknij launcher Minecraft, jeśli jest otwarty: nadpisuje on swoją listę instalacji.
windows-way-ok = Utwórz instalację
windows-toast-show = Pokaż
windows-way-where = Gdzie grać
windows-way-official = { games-official }
windows-way-will-modrinth = Modrinth App nie instalował jeszcze u ciebie tej gry, więc sam otworzy paczkę: zainstaluje grę i od razu zrobi z niej instalację.
windows-way-will-theirs = Mody i samą grę pobierze { $launcher }. Nowa instalacja pojawi się w „{ games-title }”, gdy wrócisz do Modivi; usuwa się ją w samym { $launcher }.
windows-way-open = Otwórz w { $launcher }
windows-way-opened = { $launcher } otwiera się z paczką
windows-way-not-opened = Nie udało się otworzyć { $launcher }
windows-way-will-install-in = W { $launcher } pojawi się instalacja „{ $name }”.
windows-way-will-their-loader = { $loader } { $version } dla Minecraft { $mc } i samą grę { $launcher } pobierze przy pierwszym uruchomieniu.
windows-way-will-their-plain = Samą grę { $launcher } pobierze przy pierwszym uruchomieniu.
windows-way-will-remove-in = Tę instalację można usunąć w samym { $launcher }.
windows-way-close = Zamknij { $launcher }, jeśli jest otwarty: Modivi wpisuje nową instalację na jego listę.
windows-way-will-their-ready = { $launcher } ma już Minecraft { $mc } z { $loader } { $version }: instalacja od razu będzie gotowa do gry.

windows-way-archive = Launcher otworzy całe archiwum, również mody spoza Modrinth. Modivi nie sprawdzi ich antywirusem. Otwieraj tylko zaufane paczki.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Wyszła { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Wyszła { $ago }](term-fresh), ale potrzebuje jej „{ $name }”
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Wszystkie te aktualizacje mają mniej niż dobę, więc żadna nie jest zaznaczona. Możesz poczekać do jutra albo zaznaczyć to, czego potrzebujesz.
       *[no] { $n } { $n ->
            [one] aktualizacja ma mniej niż dobę, więc nie jest zaznaczona. Potrzebujesz jej teraz? Zaznacz ją.
            [few] aktualizacje mają mniej niż dobę, więc nie są zaznaczone. Potrzebujesz ich teraz? Zaznacz je.
           *[many] aktualizacji ma mniej niż dobę, więc nie są zaznaczone. Potrzebujesz ich teraz? Zaznacz je.
        }
    }
