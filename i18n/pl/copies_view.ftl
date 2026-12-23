# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Ten świat leży w folderze innej gry. Wybierz tę grę w Modivi, a pojawią się tu jego kopie.

## A copy made now
copies_view-make = Skopiuj świat teraz
# "backups": the folder's own name, as it is.
copies_view-make-where = Kopia to jeden plik w folderze „backups”: sama gra też tam odkłada swoje.
copies_view-make-game = Gra jest otwarta. Zamknij ją, a będzie można kopiować.
# $error: why, a small letter first.
copies_view-make-cannot = Nie da się skopiować: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Zajmie do { $need }, na dysku jest wolne { $free }.
copies_view-make-need = Zajmie do { $need }.
copies_view-make-go = Zrób kopię
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Brakuje miejsca: potrzeba { $need }, a na dysku jest wolne { $free }. Zwolnij jeszcze { $lack }.

## While it goes. $got, $all: sizes
copies_view-waits = Zacznę, gdy skończę inne zadania
copies_view-paused = Praca jest wstrzymana
copies_view-paused-note = Zacznę, gdy zamkniesz to okno i naciśniesz „{ queue-go-on }” na górze.
copies_view-starts = Zaczynam…
copies_view-waits-game = Zamknij grę, a zacznę
copies_view-copying = Kopiuję świat: { $got } z { $all }
copies_view-copying-note = To okno można zamknąć: kopia dokończy się sama. Nie otwieraj jeszcze gry, bo kopiowanie się zatrzyma.
copies_view-checking = Sprawdzam, czy kopia jest cała
copies_view-putting = Przywracam świat: { $got } z { $all }
copies_view-putting-note = To okno można zamknąć: świat wróci sam. Nie otwieraj jeszcze gry, bo świat zostanie taki, jaki jest teraz.

## The copies there are
copies_view-reading = Sprawdzam, jakie są kopie…
# A number stands after it.
copies_view-list = Kopie tego świata
copies_view-none = Na razie żadnej. Kopie zrobione w samej grze też się tu pojawią.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Dzisiaj, { $time }
        [1] Wczoraj, { $time }
       *[other] { $when }
    }
copies_view-broken = Plik jest uszkodzony albo niezapisany do końca: nie da się z niego przywrócić świata
copies_view-folder = Pokaż plik kopii
# For a screen reader: which copy the button is of.
copies_view-folder-name = Pokaż plik kopii: { $when }
copies_view-back = Przywróć…
copies_view-back-name = Przywróć świat z kopii: { $when }
copies_view-drop = Usuń kopię
copies_view-drop-name = Usuń kopię: { $when }
copies_view-note = Kilka kopii naraz, także innych światów, można usunąć na wspólnej liście.
    .link = Otwórz listę

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Przywrócić świat „{ $world }” z kopii?
copies_view-ask-now = Teraz
copies_view-ask-then = Potem
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Grano dzisiaj o { $time }
        [1] Grano wczoraj o { $time }
       *[other] Grano { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Jak dzisiaj o { $time }
        [1] Jak wczoraj o { $time }
       *[other] Jak { $when }
    }
copies_view-ask-lost = Wszystko, co zrobiono w świecie po { $when }, zniknie z niego: nowe budowle, przedmioty, odkryty teren.
copies_view-ask-same = Świat od tamtej pory się nie zmienił: jest taki sam jak w kopii.
copies_view-ask-backup = Obecny świat w całości trafi do kopii zapasowej Modivi. Jeśli zmienisz zdanie, przywróć go w oknie „{ history-title }”.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = Świata nie ma w grze
copies_view-ask-appears = Świat znów pojawi się na liście światów w grze. Jeśli zmienisz zdanie, cofnij to w oknie „{ history-title }”.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = Kopia pochodzi z Minecrafta { $mc }, a gra jest teraz w wersji { $now }. Otwieraj ten świat w { $mc }: starsza wersja otworzy go ze stratami albo wcale.
copies_view-ask-older = Kopia pochodzi z Minecrafta { $mc }, a gra jest teraz w wersji { $now }. Gdy otworzysz świat, gra przerobi go na { $now }. Sama kopia się nie zmieni.
copies_view-ask-stays = Kopia zostanie na miejscu, można jej użyć jeszcze raz.
copies_view-ask-room = Na dysku potrzeba { $need }, wolne jest { $free }.
copies_view-ask-close = Przedtem zamknij grę.
copies_view-ask-go = Przywróć świat
