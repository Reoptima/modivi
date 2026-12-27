server-title = Sprawdź serwer

server-about = Pytam serwery z twojej listy w grze („Tryb wieloosobowy”) i ten, którego adres wpiszesz, tak samo, jak pyta je sama gra. I tylko wtedy, gdy to okno jest otwarte.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Adres serwera
    .hint = Adres serwera: play.example.org albo 192.168.1.5
    .check = Sprawdź

server-empty = W grze nie ma jeszcze serwerów.

server-empty-how = Wpisz adres powyżej albo dodaj serwer w samej grze: kliknij „Tryb wieloosobowy”, a potem „Dodaj serwer”. Następnie kliknij tu „{ common-check-again }”.

server-asking = Pytam serwer…

server-again = { common-check-again }
    .tip = Zapytać jeszcze raz wszystkie serwery. Listę serwerów też przeczytam od nowa.

server-verdict-in = Wpuści

server-verdict-version = Wersja pasuje

server-verdict-maybe = Może nie wpuścić

server-verdict-out = Nie wpuści

server-verdict-gone = Nie odpowiada

server-no-name = Nie ma takiego adresu. Sprawdź, czy jest dobrze wpisany w grze.

server-closed = Serwer nie odpowiada: jest wyłączony albo ma inny adres lub [port](term-port).

server-silent = Pod tym adresem coś jest, ale nie odpowiada jak serwer Minecrafta.

server-same-game = Ta sama wersja gry: { $version }.
    .named = Ta sama wersja gry: { $version } ({ $server }).

server-other-game = Na serwerze jest wersja { $theirs }, a u ciebie { $mine }. Gra powie „Niezgodna wersja!”: potrzebujesz tej samej wersji co serwer.
    .unnamed = Na serwerze jest inna wersja gry, a u ciebie { $mine }. Gra powie „Niezgodna wersja!”: potrzebujesz tej samej wersji co serwer.

server-players = Grają: { $online } z { $max }.
    .only = Grają: { $online }.
    .hidden = Serwer nie mówi, ilu graczy na nim jest.

server-players-names = Grają: { $online } z { $max } — { $names }.
    .only = Grają: { $online } — { $names }.

server-full = Serwer jest pełny: wpuści cię, gdy ktoś wyjdzie.

server-other-loader = Na serwerze są mody do { $theirs }, a u ciebie { $mine }: z takimi modami się nie wejdzie.

server-mods-none = Na serwerze nie ma modów, których potrzebuje też gra.

server-mods-same = Masz wszystkie mody serwera, w tych samych wersjach ({ $n }).

server-mods-missing = Nie masz modów, które są na serwerze ({ $n }): { $names }.

server-get = Zainstaluj brakujące ({ $n })
    .tip = Znajdę te mody na Modrinth, w tej samej wersji co na serwerze, i zapytam, co zainstalować.

server-get-looking = Szukam na Modrinth…
server-refused = Ostatnio serwer cię nie wpuścił: { $n ->
        [one] zabrakło { $n } moda
       *[other] zabrakło { $n } modów
    }
server-refused-get = Zainstaluj
    .tip = Znajdź te mody na Modrinth dla twojej gry i zapytaj, co zainstalować

server-mod-other = { $name }: na serwerze { $theirs }, u ciebie { $ours }.

server-mod-versions = Inne wersje
    .tip = Wszystkie wersje tego moda: możesz zainstalować tę, która jest na serwerze.

server-mods-cut = Serwer nie przysłał całej listy modów: jest za długa. Sprawdziłem to, co przyszło.

server-neoforge = Serwer działa na NeoForge: nie mówi z góry, jakie ma mody. Sprawdziłem tylko wersję gry. Lista modów jest zwykle na stronie serwera albo u jego właściciela.

server-no-mods = Serwer nie mówi, jakie ma mody: tak robią zwykłe serwery i serwery na Fabric. Sprawdziłem tylko wersję gry. Lista modów jest zwykle na stronie serwera albo u jego właściciela.

server-ms = Odpowiedź: { $ms } ms

server-get-title = Zainstalować mody do serwera „{ $server }”?
    .ok = Zainstaluj

server-get-note = Mody biorę tylko z Modrinth i sprawdzam każdy plik.

server-group-same = Nie masz — pobrać z Modrinth tę samą wersję co na serwerze

server-group-near = Na Modrinth nie ma takiej wersji — zainstalować inną? Z nią serwer może cię nie wpuścić.
server-group-newest = Brakowało ich do serwera — najnowsza wersja dla twojej gry

server-get-line = { $name } { $version }

server-near-line = { $name }: na serwerze { $theirs }, na Modrinth jest { $ours }

server-get-not-found = Nie znalazłem na Modrinth dla twojej gry ({ $n }): { $names }. Zapytaj właściciela serwera, skąd je wziąć: wiele serwerów ma własny plik modpacka. Jeśli teraz nie masz internetu, spróbuj później.

server-get-none = Nie znalazłem tych modów na Modrinth dla twojej gry. Poproś właściciela serwera o plik jego modpacka.
