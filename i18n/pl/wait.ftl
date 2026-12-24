# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } i { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Sprawdzone dzisiaj o { $time }.
        [1] Sprawdzone wczoraj o { $time }.
       *[other] Sprawdzone { $when }.
    }
wait-count = { $n ->
        [one] Gotowy jest { $n } mod
        [few] Gotowe są { $n } mody
       *[many] Gotowych jest { $n } modów
    } z { $all }.

wait-page = Poczekaj na mody
    .about = Zaznacz mody, bez których nie przejdziesz, a na „{ main-nav-home }” zobaczysz, które z nich wyszły już na { $version }.
    .go = Czekam na { $version }…
wait-page-next = Poczekaj na następną wersję
    .about = Kiedy wyjdzie nowa wersja Minecrafta, na „{ main-nav-home }” zobaczysz, które mody są na nią gotowe.
    .go = Czekam na następną
wait-page-waiting = Czekamy na { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }
wait-page-names = { $names }.
wait-who = Wybierz mody…
wait-stop = Nie czekaj dłużej

wait-choose = Czekaj na Minecraft { $version }
    .about = Zaznacz mody, bez których nie przejdziesz. Kiedy wszystkie zaznaczone wyjdą na { $version }, na „{ main-nav-home }” pojawi się przycisk przejścia.
    .ok = Czekaj
wait-choose-ready = { $n ->
        [one] Gotowy jest już { $n } mod
        [few] Gotowe są już { $n } mody
       *[many] Gotowych jest już { $n } modów
    } z { $all }
wait-choose-list = Jeszcze niegotowe
wait-choose-risk = Bez niego znikną rzeczy w { $place }
wait-choose-held = Sam już wyszedł, ale potrzebuje { $kind ->
        [library] biblioteki { $needs }, a jej
       *[mod] moda { $needs }, a jego
    } jeszcze nie ma
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Sam już wyszedł, ale jeszcze nie działa razem z { $needs }
wait-choose-stale = Bez aktualizacji od ponad roku, może nigdy nie wyjść
wait-choose-updated = Zaktualizowany { $ago }
wait-choose-not-yet = Nie ma jeszcze wersji na nią
wait-choose-libraries = Bibliotek nie trzeba zaznaczać: mod uznaję za gotowy, kiedy wyszły też potrzebne mu biblioteki.
wait-choose-unknown = { $n ->
        [1] Mod { $names } nie jest z Modrinth, więc nic się o nim nie dowiem. Zajrzyj na stronę autora.
       *[other] Mody { $names } nie są z Modrinth, więc nic się o nich nie dowiem. Zajrzyj na strony autorów.
    }
wait-choose-net = Dopóki czekasz, Modivi raz dziennie pyta Modrinth i { $loader }, co wyszło.

wait-home = Czekamy na Minecraft { $version }
wait-home-next = Czekamy na następną wersję Minecrafta
    .text = Najnowsza jest teraz { $version } i właśnie ją masz. Kiedy wyjdzie następna, pokażę, które mody są na nią gotowe.
wait-home-ready = Na Minecraft { $version } wyszły wszystkie mody, na które czekasz
wait-home-off = { $n ->
        [1] { $names } jeszcze nie wyszedł: przy przejściu się wyłączy.
       *[other] { $names } jeszcze nie wyszły: przy przejściu się wyłączą.
    }
wait-home-asking = Sprawdzam, co już wyszło…
wait-home-silent = Na razie nie udało się sprawdzić, co wyszło. Spróbuję jeszcze raz później.
wait-home-loader = { $loader } na nią jeszcze nie wyszedł, a bez niego mody nie działają.
wait-home-newer = Wyszła już { $version } i mody mogą wychodzić od razu na nią.
wait-home-held = Został { $name }: sam już wyszedł, ale { $kind ->
        [library] jego biblioteka { $needs }
       *[mod] potrzebny mu mod { $needs }
    } jeszcze nie.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Został { $name }: sam już wyszedł, ale jeszcze nie działa razem z { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Nowe wersje już wyszły, zostało sprawdzić same pliki.
wait-home-part = { $n ->
        [1] { $came } już wyszedł.
       *[other] { $came } już wyszły.
    } Brakuje jeszcze: { $rest }.
wait-home-names = Brakuje jeszcze: { $names }.
wait-home-old = { $site ->
        [none] Tak było { $ago }: od tego czasu nie ma połączenia.
       *[other] Tak było { $ago }: od tego czasu { $site } nie odpowiada.
    }
wait-newer = Czekaj na { $version }
wait-how = Jak przejść
wait-absent = Czekamy jeszcze na { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    } na { $version }
    .about = { $names }. Gdy wyjdą, zainstalujesz je stąd.
wait-put = Na { $version } wyszły: { $names }
    .ok = Zainstaluj
wait-missing = Tych modów nie było na { $version }, gdy instalowano grę. Gdy wyjdą, w „{ main-nav-home }” pojawi się przycisk „{ wait-put.ok }”.
wait-missing-out = { $name }: już wyszedł
