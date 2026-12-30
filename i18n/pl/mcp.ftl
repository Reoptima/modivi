mcp-title = Aplikacje AI
mcp-about = Claude, ChatGPT lub inna AI na tym komputerze będzie mogła pracować z twoimi modami przez Modivi. Własnej AI w Modivi nie ma.
mcp-tools = Pozwól AI pytać Modivi
    .hint = Zobaczy mody, problemy, crashe, ustawienia i nazwy światów.
mcp-deeds = Może zmieniać grę
    .hint = Instalować, aktualizować i wyłączać mody, zmieniać ustawienia. Najpierw pokaże plan.
mcp-alone = Rób od razu, bez przycisku „{ mcp-plan-yes }”
    .hint = AI decyduje sama. Cofnąć można w oknie „{ history-title }”.
mcp-private = Odpowiedzi Modivi trafiają do AI, którą podłączysz.
    .hint = Twoją nazwę w systemie, nick, foldery, adresy serwerów i czat Modivi usuwa z odpowiedzi.
mcp-past = Zaznaczenia dotyczą tego, co AI robi przez Modivi.
    .hint = Jeśli ma własny dostęp do plików komputera, może zmieniać grę także bez Modivi. Takich zmian Modivi nie cofnie.
mcp-connect-open = Połącz…
mcp-history = Co zmieniła AI
mcp-moved = Modivi leży teraz w innym miejscu i AI go nie znajdzie. Połącz ją jeszcze raz.
mcp-connect = Połącz AI
mcp-connect-needs = Potrzebna jest aplikacja na tym komputerze: z przeglądarki ani telefonu się nie uda.
mcp-connect-place = AI będzie uruchamiać Modivi stamtąd, gdzie leży teraz, a ten folder może kiedyś zostać wyczyszczony. Najpierw przenieś Modivi w stałe miejsce.
mcp-connect-drag = Modivi działa teraz z tymczasowego miejsca i później AI go tam nie znajdzie. Przeciągnij Modivi do folderu „Aplikacje” i otwórz go stamtąd.
mcp-claude = Claude
mcp-claude-about = Claude otworzy stronę Modivi: kliknij na niej „Install”. Czerwone ostrzeżenie pokazuje przy każdym rozszerzeniu z pliku.
mcp-claude-connect = Połącz z Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT otworzy stronę Modivi: kliknij na niej „Połącz”. Codex połączy się razem z nim.
mcp-chatgpt-again = Jeśli Modivi już tam jest, najpierw go usuń, a potem połącz: inaczej ChatGPT dalej będzie uruchamiać Modivi ze starego miejsca.
mcp-chatgpt-connect = Połącz z ChatGPT
mcp-connect-shown = Strona Modivi jest otwarta w { $app }.
mcp-connect-none = Na tym komputerze nie znaleziono aplikacji { $app }.
mcp-connect-failed = Nie udało się otworzyć strony Modivi w { $app }.
mcp-other = Inna aplikacja
mcp-other-about = Każda, która umie podłączać programy przez MCP: LM Studio, Claude Code.
mcp-other-copy = Skopiuj ustawienie
mcp-other-copied = Skopiowano. Wklej je w ustawieniach aplikacji.
mcp-connect-then = Potem napisz do AI zwykłymi słowami, na przykład: „Sprawdź przez Modivi, dlaczego gra się wysypuje, i napraw to”.
mcp-connect-age = Każda AI ma własne zasady dotyczące wieku
mcp-page = Twój Minecraft: Java Edition: mody, crashe i ustawienia. Zmienia coś tylko wtedy, gdy na to pozwolisz w Modivi.
mcp-page-short = Mody, crashe i ustawienia twojego Minecraft: Java Edition
mcp-alone-ask = Pozwolić AI decydować samej?
mcp-alone-does = Będzie instalować, aktualizować i wyłączać mody oraz zmieniać ustawienia od razu, bez pytania. Mody pochodzą tylko z Modrinth, a stare pliki zostają w kopiach.
mcp-alone-risk = AI może się pomylić albo uwierzyć w cudzy opis moda. Nie może niczego usunąć na zawsze ani zmieniać światów, a nowy, mało znany mod i tak poczeka na twoje kliknięcie.
mcp-alone-yes = Pozwól
mcp-plan = { $n ->
        [one] AI proponuje { $n } zmianę
        [few] AI proponuje { $n } zmiany
       *[many] AI proponuje { $n } zmian
    }
mcp-plan-reads = AI proponuje zmiany
mcp-plan-reading = Sprawdzam, co z tego wyjdzie…
mcp-plan-back = AI prosi o przywrócenie tego, co było
mcp-plan-from = { $app } · { $ago } · gra { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = AI
mcp-plan-words = Jej słowa, Modivi ich nie sprawdzał:
mcp-plan-changed = Pliki gry zdążyły się zmienić, więc plan został policzony od nowa. Obejrzyj go jeszcze raz.
mcp-plan-yes = Zastosuj
mcp-plan-no = Odrzuć
mcp-do = { $act ->
        [update] Zaktualizuj { $name }
        [older] Wróć do poprzedniej wersji { $name }
        [add] Zainstaluj { $name }
        [on] Włącz { $name }
        [off] Wyłącz { $name }
        [remove] Schowaj { $name }
       *[copy] Skopiuj świat „{ $name }”
    }
mcp-do-settings = Ustawienie moda „{ $name }”
mcp-do-options = Ustawienie gry
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · z Modrinth
mcp-how-worlds = W { $place } są jego bloki lub przedmioty: { $lost ->
        [off] bez niego znikną
       *[older] ze starszą wersją część z nich zniknie
    }. { $copy ->
        [made] { $n ->
            [1] Modivi najpierw skopiuje ten świat.
           *[other] Modivi najpierw skopiuje te światy.
        }
       *[there] { $n ->
            [1] Kopia tego świata już jest.
           *[other] Kopie tych światów już są.
        }
    }
mcp-wait-copy = Nie da się skopiować świata „{ $world }”: { $why }
mcp-wait-room = Na kopie światów brakuje { $lack }.
mcp-wait-unread = Nie udało się odczytać pliku „{ $name }” { $version }, więc nie wiadomo, czy pasuje do pozostałych modów.
mcp-wait-new = „{ $name }” to nowy i mało znany mod: { $loads ->
        [one] { $loads } pobranie
        [few] { $loads } pobrania
       *[many] { $loads } pobrań
    }, na Modrinth od { $days ->
        [one] { $days } dnia
       *[many] { $days } dni
    }.
mcp-task = { $n ->
        [one] Plan AI: { $n } zmiana
        [few] Plan AI: { $n } zmiany
       *[many] Plan AI: { $n } zmian
    }
mcp-task-back = Przywróć to, co zmieniła AI
mcp-failed = Plan AI się nie udał, nic się nie zmieniło
mcp-failed-back = Nie udało się cofnąć zmian AI
mcp-did = { $n ->
        [one] AI wprowadziła { $n } zmianę
        [few] AI wprowadziła { $n } zmiany
       *[many] AI wprowadziła { $n } zmian
    }
mcp-did-words = { $ago } · jej słowa: „{ $why }”
mcp-did-copied = { $n ->
        [1] Skopiowano świat: { $names }
       *[other] Skopiowano światy: { $names }
    }
mcp-did-fine = Modivi sprawdził potem grę: nie ma problemów.
mcp-did-seen = Rozumiem
mcp-did-undo = Przywróć jak było
mcp-did-more = i jeszcze { $n }
