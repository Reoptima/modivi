update-note = { $beta ->
        [0] Wyszła nowa wersja Modivi: { $version }
       *[other] Wyszła wersja beta Modivi: { $version }
    }

update-note-open = Co nowego
update-note-compact =
    { $note }
    { $button }

update-note-getting = Pobieram Modivi { $version }… { $percent }%

update-note-ready = Modivi { $version } jest pobrany i sprawdzony

update-window = { $beta ->
        [0] Nowa wersja Modivi: { $version }
       *[other] Nowa wersja beta Modivi: { $version }
    }

update-window-have = Teraz masz { $version }.

update-kicker = { $beta ->
        [0] Wersja { $version }
       *[other] Wersja beta { $version }
    }

update-news-none = Tu nie napisano, co się zmieniło.

update-go = Zaktualizuj
    .tip = Pobiorę nową wersję z GitHuba, sprawdzę, czy jest cała, i wstawię ją w miejsce tej. Ta zostaje zachowana, dopóki nowa się nie uruchomi.

update-later = Później

update-page = Strona na GitHubie
    .tip = Otwórz tę wersję na stronie GitHuba

update-beta = To wersja beta: jest prawie gotowa, ale bywają w niej błędy. Jeśli coś się zepsuje, poprzednią wersję można pobrać z GitHuba.

update-no-file = Nie ma tu gotowego pliku dla twojego systemu. Możesz go wziąć ze strony na GitHubie.

update-getting = Pobrano { $done } z { $total }

update-cancel = { common-stop }

update-ready = Gotowe: Modivi { $version } jest na miejscu i sprawdzony. Uruchomić ponownie teraz?

update-ready-later = Jeśli nie teraz, ta wersja otworzy się sama, gdy następnym razem uruchomisz Modivi.

update-restart = Uruchom ponownie
    .busy = Poczekaj, aż zmiany się skończą

update-not-now = { update-later }

update-restarting = Otwieram Modivi { $version }…

update-error-answer = GitHub odpowiedział coś niezrozumiałego

update-error-busy = GitHub prosi, żeby poczekać: z tego komputera jest teraz za dużo pytań. Spróbuj za godzinę

update-error-sums = w tej wersji nie ma listy, według której sprawdza się plik, a bez sprawdzenia go nie wstawię

update-error-damaged = pobrany plik nie zgadza się z tym na GitHubie: zepsuł się po drodze. Niczego nie zmieniłem

update-error-folder = nie wolno mi zmieniać plików w folderze, w którym leży Modivi. Pobierz potrzebną wersję ze strony na GitHubie i połóż ją w miejsce tej

update-error-start = pobrana wersja się nie uruchomiła, więc przywróciłem tę, która była

update-error-start-file = pobrana wersja się nie uruchomiła. Ta, która była, leży tutaj: { $file }. Usuń z jej nazwy „.old”, a znowu zadziała

update-done = Gotowe: masz teraz Modivi { $version }

update-news-kicker = Co nowego w { $version }

update-news-title = Co nowego w Modivi

update-news-again = Ten artykuł możesz znów otworzyć w ustawieniach.

update-news-ok = Rozumiem

update-back-title = Wrócić do wersji stabilnej { $version }?
update-back-stays = Mody, światy, ustawienia i kopie zostaną bez zmian. Wszystko, co jest w „{ history-title }”, da się cofnąć także w { $version }.
update-back-not = Tego, co jest tylko w wersji beta, w { $version } nie ma. To, co dzięki temu zrobiono, zostanie, a te przyciski i strony wrócą, gdy wyjdzie nowa wersja stabilna.
update-back-queue = Najpierw dokończ lub odrzuć zmiany, które czekają w kolejce: { $version } może ich nie zrozumieć.
update-back-go = Wróć do { $version }
    .tip = Pobiorę ją z GitHuba, sprawdzę, czy jest cała, i położę w miejsce tej. Ta zostanie, dopóki tamta się nie uruchomi.

update-section = Aktualizacje Modivi

update-auto = Dawaj znać o nowych wersjach Modivi

update-auto-hint = Raz dziennie pytam GitHuba, czy wyszła nowa wersja. Pobieram ją tylko wtedy, gdy sam klikniesz „Zaktualizuj”.

update-betas = Proponuj też wersje beta Modivi
update-betas-hint = Bety są prawie gotowe, ale bywają w nich błędy. Bez zaznaczenia proponuję tylko wersje stabilne.
update-betas-stays = Modivi zostanie przy tej wersji beta, dopóki nie wyjdzie nowsza wersja stabilna.
update-back = Wróć do stabilnej { $version }
    .tip = Najpierw powiem, co się zmieni, i zapytam
update-back-any = Wróć do wersji stabilnej

update-version = { $beta ->
        [0] Masz wersję { $version }.
       *[other] Masz wersję beta { $version }.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Wersja Modivi: { $version }
       *[other] Wersja Modivi: { $version } (beta)
    }
    .tip = Otwórz „{ update-section }”
update-check = Sprawdź teraz
    .tip = Zapytaj GitHuba, czy jest nowa wersja

update-found = { $beta ->
        [0] Wyszła wersja { $version } – zobacz, co nowego
       *[other] Wyszła wersja beta { $version } – zobacz, co nowego
    }

update-latest = Masz najnowszą wersję.

update-latest-stable = Nowszej wersji stabilnej jeszcze nie ma.

update-news-open = Co nowego w wersji { $version }

update-check-failed = Nie udało się sprawdzić: { $error }
