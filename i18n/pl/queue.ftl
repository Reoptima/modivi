queue-more = Szczegóły
queue-go-on = Wznów
    .tip = Zrobię resztę, a rozpoczęte pobieranie wznowię tam, gdzie stanęło.
queue-pause-tip = Zatrzymam pracę: pobrane zostanie, a wznowić możesz w każdej chwili — pobieranie ruszy tam, gdzie stanęło.
queue-line-reading = Sprawdzam grę…
queue-line-pack = Sprawdzam, co jest w modpacku…
queue-line-getting = Pobieram { $first } · { $mb }
queue-line-getting-two = Pobieram { $first } i { $second } · { $mb }
queue-line-getting-more = Pobieram { $first } i jeszcze { $n } · { $mb }
queue-line-mb = { $got } z { $size }
queue-line-parts = w częściach
    .tip = Włączone jest „{ setup-parts }”: pobieranie tu się zatrzymywało, więc pliki przychodzą w małych częściach. Wolniej, ale dochodzi. Wyłączysz to w „{ setup-title }”.
queue-line-doing = { $task }…
queue-line-checking = Sprawdzam, co wyszło…
queue-line-pausing = Wstrzymuję…
queue-line-paused = Pauza: { $task }
queue-line-paused-mb = Pauza: { $task } · { $mb }
queue-line-game = Zamknij grę, a dokończę: { $task }
queue-line-launcher = Zamknij launcher Minecraft, a dokończę: { $task }
queue-line-offline = Zniknął internet. Wznowię sam, kiedy wróci
queue-line-more = w kolejce jeszcze { $n }
queue-line-play = potem otworzę grę
queue-line-done = Gotowe: { $task }
queue-line-failed = Nie wyszło: { $n } z { $total }
queue-line-decide = { $n ->
    [1] Jedno zadanie czeka na twoją decyzję
   *[other] Czekają na twoją decyzję: { $n }
}
queue-title = Postęp
queue-decide = Do decyzji
queue-now = Teraz: { $task }
queue-now-paused = Pauza: { $task }
queue-cancel-rest = Anuluj resztę
    .tip = To, co już jest zainstalowane, zostanie; resztę pominę. Możesz to cofnąć w „{ history-title }”.
queue-next = Dalej
queue-done = Gotowe
queue-remove = Usuń z kolejki
queue-button-named = { $button }: „{ $task }”
queue-parts = Pobierz w częściach
queue-pace-finding = Dobieram rozmiar części do tej sieci.
queue-pace-small = Ta sieć przerywa długie pobierania, więc pliki przychodzą małymi częściami. To wolniej, ale dochodzą.
queue-pace-few = Sieć zwalnia, gdy przychodzi wiele części naraz, więc przychodzi ich mniej jednocześnie. To wolniej, ale dochodzą.
queue-pace-usual = Sieć działa jak zwykle: części są duże, prędkość jest normalna.
queue-undo = Przywróć
queue-space = Miejsce na dysku
queue-stopped = zatrzymano
queue-stopped-left = zatrzymano, { $n ->
        [one] została { $n } zmiana
        [few] zostały { $n } zmiany
       *[many] zostało { $n } zmian
    }
queue-in-game = w „{ $game }”
queue-files-wait = i jeszcze { $n } { $n ->
    [one] plik czeka
    [few] pliki czekają
   *[many] plików czeka
}
queue-steps = Zrobione: { $done } z { $total }
queue-old-stay = Dopóki nowe wersje nie przyjdą, zostają stare: gra działa jak wcześniej.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Zainstaluj mimo to
    .tip = Nowe pliki zostaną zainstalowane, choć jest z nimi ten problem. Później wszystko można cofnąć.
queue-hint = Możesz instalować dalej: nowe trafi do kolejki. Wszystko da się cofnąć w „{ history-title }”.
queue-paused-hint = Podczas pauzy nic nie przepada: pobrane zostaje, a „{ queue-go-on }” ruszy tam, gdzie stanęło. W międzyczasie możesz grać: stare wersje są na miejscu.
queue-in-queue = W kolejce
queue-getting-pct = Pobieram, { $pct }%
queue-went = Gotowe
queue-not-got = Nie wyszło
queue-close = Jeszcze nie wszystko zainstalowane
queue-close-state = Zrobione: { $done } z { $total }{ $more ->
    [0] .
   *[other] , a w kolejce jeszcze { $more }.
}
queue-close-note = Jeśli zamkniesz teraz, to, co gotowe, zostanie. Resztę Modivi zaproponuje, gdy otworzysz go ponownie.
queue-close-beside = Nowa gra nie jest jeszcze skopiowana. Jeśli zamkniesz teraz, nie pojawi się: potem trzeba będzie zainstalować ją obok jeszcze raz. Stara gra się nie zmieni.
queue-close-new = Nowej instalacji nie ma jeszcze w launcherze. Jeśli zamkniesz teraz, nie pojawi się: trzeba będzie zainstalować modpack jeszcze raz.
queue-close-wait = Poczekaj
queue-close-now = Zamknij teraz
queue-left = Ostatnio nie wszystko zostało zainstalowane
queue-left-note = Zostało { $n } { $n ->
    [one] zmiana
    [few] zmiany
   *[many] zmian
}. Możesz dokończyć teraz.
queue-left-go = Dokończ instalację
queue-left-no = Nie, dzięki
queue-left-unmade = Instalacji „{ $name }” jeszcze nie ma: ostatnio Modivi zamknięto, zanim ją utworzył.
queue-left-make = Zainstaluj
queue-task-in = { $task } (dla „{ $game }”)
queue-line-in = { $what } (dla „{ $game }”)
queue-line-stopped = Zatrzymano: { $task }
queue-line-server = Zatrzymaj serwer, a dokończę: { $task }

queue-journal-error = Wprowadzono zmiany, ale nie udało się zapisać zwykłego dziennika. Sprawdź kopię w „{ history-title }”.

queue-line-copying = Kopiuję świat „{ $world }” · { $mb }
queue-line-copying-first = { $task }: kopiuję „{ $world }” · { $mb }
queue-line-putting = Przywracam świat „{ $world }” · { $mb }
queue-copies-first = Loader i mody zacznę zmieniać dopiero, gdy wszystkie kopie będą gotowe i sprawdzone.
queue-pause-copies = Gotowe kopie zostaną, a niedokończoną zacznę potem od nowa.
queue-copies-beside = Stara gra się przy tym nie zmienia: biorę z niej tylko kopie.
queue-pause-beside = To, co skopiowane, nie zostanie: potem zacznę kopiować od nowa.
