no_window-title = Modivi się nie otworzyło
no_window-text =
    Modivi nie mogło otworzyć okna. Najczęściej chodzi o kartę graficzną: okno rysuje OpenGL, a daje go jej sterownik.

    1. Zaktualizuj sterownik karty graficznej (Intel, AMD lub NVIDIA).
    2. Jeśli łączysz się z tym komputerem zdalnie albo Modivi działa w maszynie wirtualnej, otwórz je bezpośrednio na komputerze.

    Treść błędu: { $error }

no_window-why = Okno Modivi rysuje OpenGL, a jeśli nie działa, to Direct3D. Oba daje sterownik karty graficznej. Tutaj nie uruchomił się żaden z nich.
no_window-do-update = Zaktualizuj sterownik karty graficznej i uruchom komputer ponownie. Nowy sterownik jest na stronie { $maker }, a do laptopa także na stronie jego producenta.
no_window-do-update-any = Zaktualizuj sterownik karty graficznej i uruchom komputer ponownie. Nowy sterownik jest na stronie producenta karty lub komputera.
no_window-do-install = Karta graficzna { $maker } nie ma zainstalowanego własnego sterownika: Windows rysuje zapasowym, a jego OpenGL jest za stary. Zainstaluj sterownik ze strony { $maker } i uruchom komputer ponownie.
no_window-do-broken = Windows informuje, że karta graficzna nie działa (kod { $code }). Powód jest w Menedżerze urządzeń, we właściwościach karty. Najczęściej pomaga ponowne zainstalowanie jej sterownika i ponowne uruchomienie komputera.
no_window-do-remote = Łączysz się z tym komputerem zdalnie, a wtedy OpenGL często nie działa. Otwórz Modivi bezpośrednio na komputerze.
no_window-do-machine = Modivi działa w maszynie wirtualnej ({ $machine }), a jej karta graficzna nie daje potrzebnego OpenGL. Włącz akcelerację 3D w ustawieniach maszyny albo otwórz Modivi na zwykłym komputerze.
no_window-do-again = Teraz OpenGL odpowiada. Otwórz Modivi jeszcze raz. Jeśli okno znów się nie pojawi, zaktualizuj sterownik karty graficznej.
no_window-card = Karta graficzna: { $name }, sterownik { $version } z { $day }.{ $month }.{ $year }
no_window-card-bare = Karta graficzna: { $name }
no_window-error = Błąd Windows: { $said } ({ $call }, { $code })
no_window-error-none = Windows nie podał powodu ({ $call })
no_window-error-old = OpenGL tutaj: { $version }. Modivi potrzebuje wersji 2.0 lub nowszej.
no_window-error-other = Treść błędu: { $error }
no_window-site = Otwórz stronę { $maker }
no_window-copy = Kopiuj
no_window-copied = Tekst skopiowany.
