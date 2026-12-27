# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Ułatwienia dostępu
access-about = Jak Modivi pokazuje tekst, kolory i ruch. „{ common-as-system }” — tak, jak ustawiono w komputerze.

## The choices of a part ({ common-as-system } comes first)
access-on = Wł.
access-off = Wył.
# «Меньше движения»: always less motion, or never.
access-always = Zawsze
access-never = Nigdy

## The parts of the section
access-contrast = Tryb wysokiego kontrastu
    .text = Wyraźne kolory: tekst, ramki i ikony są lepiej widoczne.
# Under a part's choices, when the system has it on now.
access-contrast-system = W systemie jest teraz włączony wysoki kontrast.
access-text = Rozmiar tekstu
    .text = Wszystko w oknie robi się większe: tekst, przyciski, ikony.
    .keys = Klawisze też go zmieniają: { $key } z plusem lub minusem; { $key } i 0 — jak w systemie.
# $n: the system's text size in per cent.
access-text-system = Tekst w systemie jest większy niż zwykle: { $n }%.
access-calm = Mniej ruchu
    .text = Okna i listy pojawiają się od razu, bez płynnych ruchów.
access-calm-system = W systemie są teraz wyłączone efekty animacji.
access-calm-playful = Wyłącza też wesołe animacje z „{ setup-title }”.
access-messages = Komunikaty
    .text = Na dole okna pojawia się komunikat o tym, co zrobiono, z przyciskiem „{ windows-undo }”.
access-stay = Komunikaty nie znikają same
    .tip = Komunikat zostanie, dopóki nie naciśniesz „{ windows-toast-hide }”.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Pokazuj tak długo jak powiadomienia systemu: { $n } { $n ->
        [one] sekundę
        [few] sekundy
       *[many] sekund
    }
access-reader = Czytniki ekranu
access-reader-windows = Modivi działa z czytnikami ekranu: NVDA, JAWS, Narrator.
access-reader-mac = Modivi działa z czytnikiem ekranu VoiceOver.
access-reader-linux = Modivi działa z czytnikiem ekranu Orca.
access-reader-on = Teraz działa czytnik ekranu.

## The welcome, shown once when the system has something of it on
access-welcome-lead = W systemie włączone:
# The tick under each thing the system has on.
access-welcome-use = Używaj w Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Używaj w Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = Powiadomienia widać dłużej: { $n } { $n ->
        [one] sekundę
        [few] sekundy
       *[many] sekund
    }
    .text = Komunikaty Modivi też będą widoczne dłużej.
access-welcome-reader = Działa czytnik ekranu
access-welcome-later = Wszystko to możesz zmienić później: „{ main-nav-more }” → „{ access-title }”
access-welcome-go = Dalej
