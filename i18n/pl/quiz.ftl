# Teksty src/launcher/quiz.rs i quiz_view.rs. Uwagi są w pliku rosyjskim.

quiz-title = Dobierz mody
quiz-about = Kilka pytań — i Modivi dobierze mody do tego, jak grasz. Instaluje tylko to, czego jeszcze nie ma.
quiz-step = Krok { $n } z 2: { $name }
quiz-step-loader = Loader
quiz-step-wishes = Czego chcesz w grze
quiz-next = Dalej

quiz-loader-question = Jaki loader modów zainstalować?
quiz-loader-about = Loader uruchamia mody. Każdy mod jest zrobiony pod swój loader, więc od wyboru zależy, jakie mody możesz zainstalować.
quiz-mod-first = „{ $name }” wymaga loadera modów, a ta gra jeszcze go nie ma. Zainstaluj loader tutaj, a potem wróć po mod do „{ main-nav-catalog }”.
quiz-recommended = Polecamy
quiz-count = Modów do Minecrafta { $mc } na Modrinth: { $count }.
quiz-count-most = Najwięcej modów do Minecrafta { $mc } na Modrinth: { $count }.
quiz-site = Strona { $site }
quiz-fabric-first = Do nowych wersji gry zwykle wychodzi pierwszy: w dniu ich premiery albo wcześniej.
quiz-fabric-modivi = Modivi instaluje go samo, razem z Fabric API, i tak samo usuwa — jednym wpisem w „{ history-title }”.
quiz-fabric-guide = Jak go zainstalować i gdzie szukać modów
quiz-neoforge-old = Najwięcej modów do NeoForge jest dla Minecrafta 1.21.1: { $count }.
quiz-neoforge-big = Dla niego i dla Forge zrobiono wiele dużych modów o technice i magii — Create, Mekanism, Applied Energistics 2. Do nowych wersji gry wychodzą zwykle później.
quiz-neoforge-how = Instaluje się go własnym instalatorem ze strony NeoForge. Gdy będzie zainstalowany, Modivi go zauważy i wróci do tych pytań.
quiz-quilt = Odgałęzienie Fabric: uruchamia większość modów do Fabric, a mody biorą od niego Fabric API. Loader jest w becie od 2022 roku; swoją bibliotekę QSL Quilt zamknął w grudniu 2025. Modivi instaluje go samo.
quiz-forge = Loader, od którego w 2023 roku oddzielił się NeoForge. Potrzebny głównie do starszych paczek. Instaluje się go własnym instalatorem z jego strony.
quiz-forge-old = Najwięcej modów do Forge jest dla Minecrafta 1.20.1: { $count }.
quiz-more-loaders = Jeszcze dwa loadery: Quilt i Forge
quiz-no-numbers = Teraz nie da się sprawdzić, ile modów ma każdy: Modrinth nie odpowiedział.
quiz-loader-bar = Loader: { $loader }

quiz-with = Będziesz grać z innymi?
    .hint = Jeśli tylko w Trybie jednoosobowym, nic nie zaznaczaj.
quiz-host = Mój świat dla znajomych
    .text = W grze to przycisk „Udostępnij w LAN”: znajomi wchodzą przez Wi-Fi obok albo przez internet.
quiz-server = Na serwerze
    .text = Serwer z „Trybu wieloosobowego”. Część modów działa tam tylko wtedy, gdy serwer też je ma.
quiz-what = Co dodać?
    .hint = Możesz wybrać kilka.
quiz-faster = Szybciej
    .text = Więcej klatek, płynniejsza gra.
quiz-prettier = Ładniej
    .text = Shadery: światło, cienie, woda i niebo.
quiz-handier = Wygodniej
    .text = Mapa, receptury, podpowiedzi, ekwipunek.
quiz-new = Nowe rzeczy w grze
    .text = Moby, bloki, przygody. Światy zaczną zależeć od tych modów.

quiz-list = Co zainstaluję
quiz-group = { $wish }: { $n } z { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } z { $all }
quiz-group-none = { $wish }: nic nie zainstaluję
quiz-looking = Sprawdzam, co wyszło do Minecrafta { $mc }…
quiz-looking-new = Sprawdzam, która wersja gry pasuje i co do niej wyszło…
quiz-other-game = Do Minecrafta { $shown } nie ma loadera { $loader } z Fabric API, więc zainstaluję go do Minecrafta { $mc }.
quiz-failed = Nie udało się zapytać Modrinth: { $error }
quiz-is-off = Już jest, ale wyłączony — włączę go
quiz-taken = Już jest: { $name }
quiz-refused = Nie dogaduje się z „{ $name }”
quiz-not-out = Do { $mc } jeszcze nie ma
quiz-unasked = Nie udało się sprawdzić na Modrinth
quiz-needs-shaders = Potrzebny Iris: bez niego shadera nie widać
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Czym jest „{ $name }”: opis i obrazki
quiz-none-out = Mody z tego zestawu jeszcze nie wyszły do { $loader } { $mc }.
quiz-speed-page = Co jeszcze możesz zrobić: „{ speed-title }”
quiz-already = Już jest: { $names }
quiz-who-host = tylko u ciebie
    .tip = Znajomi nie muszą go instalować: wchodzą bez tego moda.
quiz-who-all = potrzebny u wszystkich
    .tip = Działa tylko wtedy, gdy mają go wszyscy, którzy grają razem, i serwer.
quiz-server-about = Mody na szybkość, mapę i receptury wpuści każdy serwer. Mody z nowymi blokami muszą być te same, co na serwerze — pokaże to sprawdzenie serwera.
quiz-new-about = Takich modów są tysiące i lepiej wybrać je samemu. W „{ main-nav-catalog }” są działy „{ ui-category-adventure }”, „{ ui-category-mobs }”, „{ ui-category-worldgen }” i „{ ui-category-decoration }”.
quiz-new-find = Otwórz „{ main-nav-catalog }”
quiz-api = I Fabric API — podstawa, której potrzebuje prawie każdy mod do Fabric.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Podstawa
quiz-api-row = Potrzebuje jej prawie każdy mod do Fabric: bez niej wiele z nich się nie uruchomi.
quiz-nothing-asked = Zaznacz, czego chcesz w grze.

quiz-mod-iris = Pokazuje shadery i działa razem z Sodium.
quiz-mod-oculus = Pokazuje shadery w grze z Forge.
quiz-mod-complementary = Shader: miękkie światło, cienie, woda i chmury. Włączy się od razu; wyłączyć go można na liście „{ pages-tab-shaders }”.
quiz-mod-lights = Pochodnia w ręce oświetla wszystko dookoła, nie tylko postawiona.
quiz-mod-minimap = Mała mapa w rogu ekranu.
quiz-mod-worldmap = Duża mapa wszystkiego, co już odkryłeś.
quiz-mod-jei = Receptury wszystkich przedmiotów: co z czego się robi.
quiz-mod-jade = Podpowiedź u góry ekranu: jaki blok albo stwór jest przed tobą.
quiz-mod-appleskin = Pokazuje, jak bardzo jedzenie syci.
quiz-mod-mousetweaks = Szybsze przekładanie przedmiotów w ekwipunku myszą i kółkiem.
quiz-mod-zoomify = Przybliżenie jak w lunecie, pod jednym klawiszem.
quiz-mod-e4mc = Daje twojemu światu adres, przez który znajomi wchodzą z internetu, bez ustawiania routera. Połączenie idzie przez serwery autora moda.
quiz-mod-voice = Głos z tymi, którzy grają w twoim świecie. Działa w świecie udostępnionym w LAN przez Wi-Fi obok; przez e4mc głos nie przechodzi. Nie jest zaznaczony sam: zaznacz go, jeśli chcesz rozmawiać głosem.
quiz-server-jei = Na serwerze receptury są widoczne tylko wtedy, gdy JEI jest zainstalowany również tam.
quiz-server-minimap = Niektóre serwery nie pozwalają pokazywać na mapie innych graczy i mobów.

quiz-bar-first = Najpierw zainstaluj { $loader }
quiz-by-hand = Pobierz instalator ze strony { $loader }, otwórz go, wybierz { common-install-client } i potwierdź. Instalator to plik .jar; jeśli się nie otwiera, na komputerze nie ma Javy i wtedy łatwiej wybrać Fabric. Gdy loader będzie zainstalowany, Modivi go zauważy i otworzy tę listę.
quiz-pick-fabric = Wybierz Fabric

quiz-bar = { $n ->
        [one] { $n } mod
        [few] { $n } mody
       *[many] { $n } modów
    } do { $loader } i Minecrafta { $mc }
quiz-install = Zainstaluj { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }
    .tip = Wszystko trafi jednym wpisem do „{ history-title }” — i tak samo się cofnie.
quiz-bar-none = Wszystko zaznaczone już jest
quiz-see-list = Zobacz listę

quiz-after = Po instalacji
    .catalog = Znajdź więcej modów
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Mody z tych zestawów nie dodają nowych bloków ani przedmiotów, więc twoje światy od nich nie zależą: każdy można potem wyłączyć. A jeśli coś ci się nie spodoba, wszystko wróci w oknie „{ history-title }”.
quiz-ask-check = Jeśli zainstalujesz te mody, gra może się nie uruchomić

quiz-other-no-loader = Ta instancja nie ma loadera modów. Instaluje go { $launcher }: w ustawieniach tej instancji albo w nowej instancji z Fabric. Gdy loader już tam będzie, wróć tutaj — Modivi dobierze mody.
quiz-has-loader = Loader: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = Loader zmienia { $launcher }, w ustawieniach instancji.

quiz-offer = Dobrać więcej modów?
    .text = Kilka pytań — i Modivi zaproponuje mody na szybkość, wygląd, wygodę i grę ze znajomymi. Zainstaluje tylko to, czego jeszcze nie ma.
    .later = Nie teraz
    .never = Nie pytaj więcej

quiz-ask-new = Zacząć grać z modami?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Zainstalować { $n } { $n ->
        [one] mod
        [few] mody
       *[many] modów
    }?
quiz-ok = Zainstaluj
quiz-ask-what = Modivi zainstaluje { $loader } { $version } do Minecrafta { $mc } i doda do launchera instalację „{ $name }”. Launcher sam ją wybierze.
quiz-ask-download = Samą grę { $mc } launcher pobierze, gdy klikniesz w nim „{ starter-play }”, więc pierwsze uruchomienie potrwa dłużej niż zwykle.
quiz-ask-close = Zamknij wcześniej launcher Minecraft: otwarty launcher nie zobaczy nowej instalacji.
quiz-ask-open = Launcher Minecraft jest teraz otwarty. Zamknij go, a potem kliknij „{ quiz-ok }”.
quiz-mod-menu = W menu gry pojawi się przycisk „Mody” ze wszystkimi modami i ich ustawieniami.
