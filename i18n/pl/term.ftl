# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = Klient — gra Minecraft na komputerze gracza, z którą wchodzi on na serwer. Tutaj to twoja gra w Modivi.
term-client-pack = Paczka klienta — mody, które instalują gracze, żeby wejść na serwer: wszystko, czego potrzebuje serwer, i mody tylko dla klienta dla wygody. Tutaj to mody twojej gry.
term-client-mod = Mod tylko dla klienta działa tylko w grze gracza: interfejs, minimapa, shadery, przyspieszenie. Serwer go nie potrzebuje: niektóre loadery modów go tam pomijają, a z innymi może przeszkodzić w uruchomieniu serwera.
term-server-mod = Mod tylko dla serwera działa tylko na serwerze: kopie zapasowe, uprawnienia graczy, ochrona budowli. Gracze nie muszą go instalować.
term-side = Strona moda — gdzie on działa: w kliencie, na serwerze albo i tu, i tu. Podaje ją autor moda na Modrinth albo w pliku samego moda.
term-loader = Loader modów — program, który uruchamia mody: Fabric, Quilt, Forge albo NeoForge. Mody jednego loadera nie działają w innym, więc serwer i klient muszą mieć ten sam.
term-eula = EULA — umowa licencyjna Minecrafta od Mojang: zasady dla wszystkich, którzy uruchamiają grę i serwer. Dopóki jej nie zaakceptujesz, serwer nie ruszy.
term-address = Adres serwera na tym komputerze. 127.0.0.1 to ten sam komputer, a liczba po dwukropku to port: przez niego gracze wchodzą na serwer. Zwykły port Minecrafta to 25565.
term-properties = server.properties — właściwości serwera: jego główny plik ustawień. Są tam tryb gry, poziom trudności, ilu graczy wpuszczać, port. Serwer tworzy ten plik przy pierwszym uruchomieniu.
term-java = Java — program, na którym działa Minecraft na komputerze. Nowe wersje gry wymagają nowej Javy; launcher Minecraft sam instaluje odpowiednią.
term-ram = Pamięć RAM — pamięć komputera, w której działają uruchomione programy. Gdy jej brakuje, programy zwalniają albo się zamykają.
term-game-memory = Pamięć gry — ile pamięci RAM komputera może zająć gra. Ustawia się ją w launcherze. Za mało — gra zwalnia i się wyłącza, za dużo — zwalnia cały komputer.
term-jvm-args = Argumenty JVM — wiersz ustawień Javy w instalacji w launcherze Minecraft. Liczba po -Xmx to ile pamięci może zająć gra: -Xmx6G to 6 GB.
term-port = Port — numer „wejścia” na komputerze, przez które gra łączy się z serwerem. Pisze się go w adresie po dwukropku. Zwykły port Minecrafta to 25565.
term-chunk = Chunk — kawałek świata 16 × 16 bloków. Gra tworzy, zapisuje i pokazuje świat chunkami; zasięg renderowania też liczy się w chunkach.
term-datapack = Paczka danych — zestaw danych dla świata: receptury, budowle, nowe zasady. Zwykle leży w folderze świata i działa tylko w nim.
term-no-spawn = Potwór nie pojawi się tam, gdzie jest światło pochodni i innych bloków; na szkle, liściach, lodzie, dolnej płycie, ścieżce czy polu uprawnym; gdzie jest mniej niż dwa bloki wysokości; w wodzie i na torach; bliżej niż 24 bloki od punktu odrodzenia świata; w biomach „Pola grzybowe” i „Mroczna głębia”. Potwory nie pojawiają się też bliżej niż 24 bloki od gracza. Pająkowi wystarczy jeden blok wysokości, ale potrzebuje więcej szerokości, a endermanowi trzy bloki: warstwa nie zaznacza ich miejsc. Szlamy i utopce mają własne zasady.
term-portal-search = Gdzie gra szuka portalu: kwadrat wokół potrzebnego punktu po tamtej stronie, w Netherze 16 bloków w każdą stronę, na Nadziemiu 128, na dowolnej wysokości. Gra bierze najbliższy portal w nim, a jeśli nie ma żadnego, buduje nowy obok punktu.
term-portal-one-way = Portal w jedną stronę prowadzi do portalu, z którego droga powrotna nie wraca do niego, tylko do trzeciego. Gra nie pamięta par: przy każdym przejściu od nowa szuka najbliższego portalu po tamtej stronie.
term-fresh = W zupełnie nowej wersji częściej zdarzają się błędy: mało kto już ją sprawdził. Autor zwykle szybko je naprawia, więc lepiej poczekać dzień lub dwa.
