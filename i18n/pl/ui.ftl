ui-tag-beta = {" "}(beta)
ui-tag-alpha = {" "}(alfa)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } i jeszcze { $rest }
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, aktualizacje: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Będzie dostępny za { $n } { $n ->
        [one] sekundę
        [few] sekundy
       *[many] sekund
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Poczekaj jeszcze { $n } { $n ->
        [one] sekundę
        [few] sekundy
       *[many] sekund
    }: przycisk zadziała, gdy pasek na nim się zapełni.
ui-waiting = Chwileczkę
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = Możesz też nacisnąć Alt + strzałka w lewo albo boczny przycisk myszy „wstecz”.

ui-failed-start = Nie udało się

ui-category-adventure = Przygoda
ui-category-cursed = Dziwne
ui-category-decoration = Dekoracje
ui-category-economy = Ekonomia
ui-category-equipment = Wyposażenie
ui-category-food = Jedzenie
ui-category-game-mechanics = Mechaniki gry
ui-category-library = Biblioteki
ui-category-magic = Magia
ui-category-management = Zarządzanie
ui-category-minigame = Minigry
ui-category-mobs = Stworzenia
ui-category-optimization = Optymalizacja
ui-category-social = Towarzyskie
ui-category-storage = Przechowywanie
ui-category-technology = Technologia
ui-category-transportation = Transport
ui-category-utility = Narzędzia
ui-category-worldgen = Generowanie świata

ui-sides-both-optional = w grze; na serwerze — jeśli chcesz
ui-sides-both = i w grze, i na serwerze
ui-sides-client = tylko w grze: [mod tylko dla klienta](term-client-mod)
ui-sides-server = tylko na serwerze: [mod tylko dla serwera](term-server-mod)
ui-sides-client-plain = tylko w grze
ui-sides-server-plain = tylko na serwerze

ui-count-millions = { $whole },{ $tenth } mln
ui-count-thousands = { $n } tys.
ui-thousands = {"\u00A0"}

ui-size-gb = { $whole },{ $tenth } GB
ui-size-mb = { $n } MB
ui-size-kb = { $n } KB

ui-day = { $day } { $month ->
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
        [12] grudnia
       *[other] {""}
    }

ui-ago-now = przed chwilą
ui-ago-minutes = { $n } { $n ->
        [one] minutę
        [few] minuty
       *[many] minut
    } temu
ui-ago-hours = { $n } { $n ->
        [one] godzinę
        [few] godziny
       *[many] godzin
    } temu
ui-ago-days = { $n } { $n ->
        [one] dzień
        [few] dni
       *[many] dni
    } temu

ui-files = { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }

ui-size-mb-tenths = { $whole },{ $tenth } MB
ui-retry = Ponów
ui-details = Szczegóły
ui-copy = Skopiuj

ui-wait-skip = Nie czekaj więcej
    .tip = Przycisk zadziała od razu, a pytanie zostanie. Czekanie można włączyć z powrotem w „{ setup-title }”.
