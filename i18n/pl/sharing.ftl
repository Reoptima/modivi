sharing-title = Udostępnij modpack
sharing-about = Oddaj swój modpack plikiem, obrazkiem albo przez Wi-Fi — albo weź cudzy.

sharing-give = Daj swój

sharing-take = Weź cudzy

sharing-picture = Obrazek modpacka

sharing-picture-hint = Najprościej: skopiuję obrazek — wklej go na czat. Temu, kto go dostanie, wystarczy go skopiować i nacisnąć w Modivi „{ sharing-take-paste }” albo { $keys }. Do obrazka trafia tylko to, co jest na Modrinth.

sharing-picture-make = Zrób obrazek

sharing-wifi = Przez Wi-Fi — na komputer obok

sharing-wifi-hint = Jeśli oba komputery są w tej samej sieci Wi-Fi. Przechodzi wszystko, nawet mody spoza Modrinth. Na drugim komputerze otwiera się „Weź cudzy” i „Przez Wi-Fi”.

sharing-wifi-start = Udostępnij przez Wi-Fi

sharing-file = Plik modpacka

sharing-file-hint = Temu, kto dostanie ten plik, wystarczy wybrać go w Modivi, w „{ sharing-take }”, albo przeciągnąć do okna — i będzie miał te same mody, paczki zasobów i shadery. Plik otworzy się też w Prism i w Modrinth App.

sharing-save = Zapisz wszystko w „Pobrane”

sharing-pick = Wybierz, co dodać…
    .tip = Odłóż to, czym nie chcesz się dzielić, albo weź tylko to, co trzeba

sharing-list = Lista tekstem

sharing-list-hint = Nazwy i linki — żeby wysłać na czacie.

sharing-copy = Skopiuj listę

sharing-copied = Lista skopiowana — wklej ją na czat

sharing-server = Mody na serwer

sharing-server-hint = Zapakuję do osobnego folderu tylko to, czego potrzebuje serwer (bez minimap, shaderów i innych rzeczy „dla oczu”), i napiszę, który Fabric tam zainstalować.

sharing-server-make = Zbierz mody dla serwera
sharing-server-own = Serwer jest na tym komputerze? Otwórz „{ own_server-title }”
    .tip = Tam Modivi sam porówna mody serwera z twoimi i je poprawi

sharing-server-done = Mody dla serwera zebrane: { $folder }

sharing-server-failed = Nie udało się zebrać modów dla serwera: { $error }

sharing-take-wifi = Przez Wi-Fi

sharing-take-wifi-hint = Jeśli komputer z modpackiem jest obok, w tej samej sieci Wi-Fi, i kliknięto na nim już „Udostępnij przez Wi-Fi”.

sharing-take-wifi-find = Szukaj modpacków w pobliżu

sharing-take-picture = Obrazkiem

sharing-take-picture-hint = Skopiuj obrazek modpacka z czatu i naciśnij „{ sharing-take-paste }” (albo { $keys }). Obrazek zapisany w pliku wybierz przyciskiem albo przeciągnij do tego okna.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Wklej obrazek
    .tip = Wezmę obrazek, który skopiowałeś, jak przez { $keys }, i pokażę, co jest w tym modpacku.
sharing-take-picture-choose = Wybierz obrazek…

sharing-take-file = Plikiem

sharing-take-file-hint = Plik modpacka (.mrpack) wybierz przyciskiem albo przeciągnij do tego okna. Najpierw pokażę, co się zmieni, i dopiero potem zapytam.
sharing-take-file-choose = Wybierz plik modpacka…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Otworzy się okno wyboru pliku, od razu w „Pobranych”. Wybrać można też z każdego innego folderu.

sharing-pack-saving = Zapisuję modpack…

sharing-pack-saved = Modpack zapisany: { $file }

sharing-pack-failed = Nie udało się zapisać modpacka: { $error }

sharing-picture-name = Modpack do Minecrafta { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } mod
        [few] { $n } mody
       *[many] { $n } modów
    }

sharing-picture-packs = { $n ->
        [one] { $n } paczka zasobów
        [few] { $n } paczki zasobów
       *[many] { $n } paczek zasobów
    }

sharing-picture-shaders = { $n ->
        [one] { $n } shader
        [few] { $n } shadery
       *[many] { $n } shaderów
    }

sharing-picture-how = Skopiuj ten obrazek i naciśnij w Modivi „{ sharing-take-paste }” albo { $keys } — i będziesz mieć taki sam modpack.

sharing-picture-left = { $n ->
        [1] Nie zmieścił się w obrazku, bo nie ma go na Modrinth: { $names }. Taki plik da się przekazać tylko w pliku modpacka.
       *[other] Nie zmieściły się w obrazku, bo nie ma ich na Modrinth ({ $n }): { $names }. Takie pliki da się przekazać tylko w pliku modpacka.
    }

sharing-picture-copy = Skopiuj obrazek

sharing-picture-save = Zapisz w „Pobrane”

sharing-picture-copied = Obrazek skopiowany — wklej go na czat ({ $keys })

sharing-picture-saved = Obrazek zapisany: { $file }

sharing-picture-save-failed = Nie udało się zapisać obrazka: { $error }

sharing-picture-too-big = Nie udało się zrobić obrazka: tyle plików nie zmieści się w jednym. Lepiej zapisz plik modpacka.

sharing-picture-empty = Nie udało się zrobić obrazka: żadnego z wybranych plików nie ma na Modrinth.

sharing-give-title = Udostępniam przez Wi-Fi

sharing-give-code = Kod modpacka

sharing-give-how = Na drugim komputerze otwórz Modivi, potem „{ main-nav-more }”, „{ sharing-title }”, kartę „{ sharing-take }” i „{ sharing-take-wifi }”. Będzie tam ten modpack z kodem { $code }.

sharing-give-waiting = Czekam, aż ktoś weźmie modpack…

sharing-give-served = Oddane pliki: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] Windows może zapytać, czy Modivi może korzystać z sieci. Kliknij „{ $allow }” — inaczej inne komputery cię nie zobaczą.
    [macos] macOS może zapytać, czy Modivi może przyjmować połączenia przychodzące. Zezwól — inaczej inne komputery cię nie zobaczą.
   *[other] Jeśli na komputerze jest włączona zapora, zezwól w niej Modivi na połączenia przychodzące — inaczej inne komputery cię nie zobaczą.
}
sharing-allow-access = Zezwalaj na dostęp
sharing-cancel = Anuluj

sharing-give-trouble = Inne komputery cię nie widzą?

sharing-give-trouble-text = { $os ->
    [windows] Sprawdź, czy jesteście w tej samej sieci Wi-Fi i czy to nie sieć dla gości. Jeśli Windows pytał o sieć i kliknięto „{ $cancel }”, zezwól Modivi na sieć w ustawieniach Windows: znajdź Modivi na liście i zaznacz oba pola. Do tego potrzebne są uprawnienia administratora tego komputera.
    [macos] Sprawdź, czy jesteście w tej samej sieci Wi-Fi i czy to nie sieć dla gości. Jeśli macOS pytał o sieć i połączenia zablokowano, zezwól na nie Modivi w ustawieniach zapory macOS. Do tego potrzebne są uprawnienia administratora tego komputera.
   *[other] Sprawdź, czy jesteście w tej samej sieci Wi-Fi i czy to nie sieć dla gości. Jeśli na komputerze jest włączona zapora (na przykład ufw albo firewalld), zezwól w niej Modivi na połączenia przychodzące.
}

sharing-give-settings = Otwórz ustawienia Windows

sharing-give-stopped = Udostępnianie przez Wi-Fi zakończone: przez 15 minut nikt nie wziął modpacka.

sharing-give-failed = Nie udało się zacząć udostępniania przez Wi-Fi: { $error }

sharing-give-resume-title = Trwało udostępnianie modpacka przez Wi-Fi

sharing-give-resume = Modivi zamknął się w trakcie udostępniania modpacka. Udostępnić go znowu, żeby dało się wziąć całość?

sharing-give-resume-ok = Udostępnij znowu

sharing-give-resume-no = Nie trzeba

sharing-take-title = Modpacki w pobliżu

sharing-take-looking = Szukam modpacków w twojej sieci Wi-Fi…

sharing-take-none = Na razie nikogo. Sprawdź:

sharing-take-none-shared = na drugim komputerze kliknięto „Udostępnij przez Wi-Fi” i widać tam kod;

sharing-take-none-network = jesteście w tej samej sieci Wi-Fi i to nie sieć dla gości;

sharing-take-none-allowed = jeśli tam pytano, czy Modivi może korzystać z sieci, trzeba było na to zezwolić.

sharing-take-found = Porównaj kod z ekranem drugiego komputera i kliknij „Weź”.

sharing-take-other-game = Ten modpack jest do Minecrafta { $theirs }, a ty masz { $mine }.

sharing-take-get = Weź

sharing-take-failed = Nie udało się wziąć modpacka: { $why }

sharing-take-unreachable = drugi komputer nie odpowiada. Może okno udostępniania jest tam już zamknięte? Spróbuj jeszcze raz.

sharing-take-cut = połączenie się zerwało. Spróbuj jeszcze raz.

sharing-take-too-big = modpack jest za duży.

sharing-take-listing = Pobieram listę…

sharing-take-unfinished = Nie dokończono: modpack przez Wi-Fi, odebrane pliki: { $done } z { $total }.

sharing-take-wrong = plik „{ $file }” nie przyszedł taki, jak na liście.

sharing-get-from-friend = Pliki przyjdą prosto z drugiego komputera — internet nie jest do tego potrzebny.

sharing-get-title = Biorę modpack przez Wi-Fi

sharing-get-step-list = Lista

sharing-get-step-files = Pliki

sharing-get-step-put = Instalacja

sharing-get-step-check = Sprawdzenie
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: gotowe
sharing-get-step-now = { $step }: teraz

sharing-get-files = Odebrane pliki: { $done } z { $total } ({ $size } z { $all })

sharing-get-now = Teraz: { $file }

sharing-get-waiting = Drugiego komputera teraz nie widać. Czekam, aż znowu otworzy się na nim udostępnianie przez Wi-Fi — wszystko, co przyszło, zostaje.

sharing-get-later = Możesz zamknąć okno, a nawet Modivi: następnym razem będę kontynuować od tego samego miejsca.

sharing-get-paused = Nie dokończono: odebrane pliki: { $done } z { $total }. Kontynuować? Na drugim komputerze trzeba znowu otworzyć udostępnianie przez Wi-Fi.

sharing-get-putting = Kładę pliki na miejsce…

sharing-get-done = Gotowe! Wszystkie pliki są na miejscu: { $n }.

sharing-get-missing = Pliki nie na miejscu: { $n } — { $names }. Możesz spróbować jeszcze raz.

sharing-get-continue = Kontynuuj

sharing-get-cancel = Anuluj całkiem

sharing-pick-title = Co dodać do modpacka

sharing-pick-hint = Odznacz to, czym nie chcesz się dzielić — albo naciśnij „{ windows-untick-all }” i zaznacz tylko to, co trzeba. To, bez czego zaznaczone mody się nie uruchomią, dodam automatycznie.

sharing-pick-find = Szukaj…

sharing-pick-mods = Mody ({ $n })

sharing-pick-libraries = Biblioteki ({ $n })

sharing-pick-packs = Paczki zasobów ({ $n })

sharing-pick-shaders = Shadery ({ $n })

sharing-pick-needed = potrzebny dla „{ $name }”

sharing-pick-strange = spoza Modrinth: przyjdzie bez zaznaczenia

sharing-pick-strange-picture = spoza Modrinth: nie zmieści się w obrazku

sharing-strangers = Spoza Modrinth: { $names }. { $n ->
    [one] Ten mod przyjdzie bez zaznaczenia, a ten, kto go weźmie, sam zdecyduje, czy go zainstalować.
   *[other] Te mody przyjdą bez zaznaczenia, a ten, kto je weźmie, sam zdecyduje, czy je zainstalować.
}

sharing-pick-save = Zapisz w „Pobrane” ({ $n })

sharing-pick-picture = Zrób obrazek ({ $n })

sharing-pick-wifi = Udostępnij przez Wi-Fi ({ $n })


sharing-import-failed = Nie udało się otworzyć modpacka: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = ten plik nie jest obrazkiem albo nie da się go otworzyć

sharing-import = Zainstalować modpack „{ $name }”?
    .ok = Zainstaluj
    .nothing = Nie ma czego instalować: wszystko z tego modpacka już masz.
    .pick = Zaznacz, co wziąć. Twoje mody, których nie ma w modpacku, zostaną na miejscu.

sharing-world-card-hint = Jeden plik: twój świat i mody, z którymi w nim grano.

sharing-world-card-button = Wybierz świat

sharing-world-take = Świat z modami

sharing-world-take-hint = Plik świata (.mrpack lub .zip) wybierz przyciskiem albo przeciągnij do tego okna. Świat pojawi się w „Trybie jednoosobowym” obok twoich, a twoje światy zostaną, jakie są.
sharing-world-take-choose = Wybierz plik świata…

sharing-world-import = Zainstalować świat „{ $world }” z modami?
    .alone = Zainstalować świat „{ $world }”?

sharing-way-why-game = Modpack jest dla „{ $theirs }”, a ty masz „{ $mine }”: dlatego jako osobna instalacja. Twoja gra i jej światy się nie zmienią.
sharing-way-why-mods = „{ $game }” ma już własne mody, a modpack składano bez nich: dlatego jako osobna instalacja.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Gdzie utworzyć folder nowej instalacji

sharing-get-blocked = Pliki zablokowane przez antywirusa: { $n }. Nie pobiorę ich ponownie.

sharing-changed-pack = Jeśli modpack się zmienił, anuluj pobieranie i wybierz go ponownie.
