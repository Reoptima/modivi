# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Suche
    .tip = Finde alles: eine Seite, einen Mod oder eine seiner Einstellungen ({ $keys })
search-hint = Was suchst du? Eine Seite, einen Mod oder eine Einstellung
search-start = Zum Beispiel: „ruckelt“, „Sodium“, „Nebel“ oder „rückgängig“.
search-nothing = Nichts gefunden. Versuch ein anderes Wort – oder such auf Modrinth.
search-reading = Ich lese die Einstellungen der Mods …
search-layout = Sieht aus, als wäre eine andere Tastaturbelegung an gewesen. Ich suche „{ $query }“.
search-group-places = Seiten und Aktionen
search-group-items = Installiert
search-more = { $n } weitere – zeigen
search-modrinth = Auf Modrinth nach „{ $query }“ suchen
    .sub = Neue Mods für dein Spiel
search-keys-pick = auswählen
search-keys-open = öffnen
search-keys-close = schließen
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Ressourcenpaket
    [shader] Shader
    [datapack] Datenpaket
    [plugin] Plugin
    [library] Bibliothek
   *[mod] Mod
}
search-off = aus
search-on-value = an
search-off-value = aus

## Where each place is in the window: under its name

search-spot-menu = Menü
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Mein Spiel: kann ich spielen?
    .words = Start Hauptseite Prüfung Probleme Fehler alles reparieren bereit Welten kann ich spielen
search-go-mods = Meine Mods
    .words = Modpack Liste installiert einschalten ausschalten entfernen löschen Bibliotheken Helfer
search-go-updates = Aktualisierungen
    .words = Aktualisierungen alles aktualisieren neue Versionen veraltet { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Ausgeschaltete Mods
    .words = deaktiviert abgeschaltet funktionieren nicht
search-go-packs = { pages-tab-packs }
    .words = Texturen Texturenpakete Resource Packs Bilder Sounds Töne
search-go-shaders = { pages-tab-shaders }
    .words = Schatten Licht Grafik schön Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = Datapacks Welten
search-go-catalog = { main-nav-catalog }
    .words = neue Mods Katalog herunterladen installieren hinzufügen Modrinth Ressourcenpakete Shader
search-go-crashes = { main-nav-crashes }
    .words = stürzt ab Crash schließt sich startet nicht Fehler kaputt
search-go-more = { main-nav-more }
    .words = andere Weiteres Menü
search-go-upgrade = { pages-tab-upgrade }
    .words = Spiel aktualisieren Version wechseln Minecraft
search-go-speed = { speed-title }
    .words = Lag laggt langsam ruckeln FPS schneller beschleunigen Leistung optimieren Sichtweite Sodium Lithium Speicher Arbeitsspeicher RAM
search-go-keys = { keys-title }
    .words = Steuerung Tastenbelegung Knöpfe Konflikt gleiche Taste zwei Aktionen neu belegen Kürzel
search-go-server = { more-server }
    .words = Server Mehrspieler beitreten verbinden darf ich rein Server-Mods
search-go-own-server = { own_server-title }
    .words = eigener Server mein Server Server-Ordner server.properties eula Server-Mods synchronisieren Synchronisierung Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = geben senden speichern Datei mrpack Bild WLAN Wi-Fi exportieren Mod-Liste
search-go-take = Fremdes Modpack holen
    .words = bekommen annehmen importieren öffnen Datei mrpack Bild WLAN Wi-Fi Freund
search-go-world = { world_share-title }
    .words = Welt teilen Welt senden Welt speichern Karte Freund
search-go-history = { history-title }
    .words = Verlauf Änderungsverlauf rückgängig zurücknehmen zurück wiederherstellen Sicherung Backup was hat sich geändert
search-go-cleaning = { space-title }
    .words = Speicherplatz frei machen löschen alt Sicherungen Logs Berichte Cache
search-go-access = { access-title }
    .words = Barrierefreiheit Bedienungshilfen großer Text Schrift klein schlecht lesbar Kontrast hoher Kontrast Sprachausgabe Screenreader NVDA Animation Bewegung Benachrichtigungen Meldungen
search-go-settings = Modivi-Einstellungen
    .words = Optionen Programm Beta Versionen
search-go-memory = { setup-memory-title }
    .words = Arbeitsspeicher RAM Gigabyte zu wenig Speicher zuweisen
search-go-language = Sprache
    .words = Fenstersprache Übersetzung Deutsch Englisch
search-go-update = Version und Aktualisierungen von Modivi
    .words = Modivi aktualisieren nach Updates suchen Version Versionsnummer welche Version Beta neu
search-go-playful = { setup-playful }
    .words = Animationen Animation Bewegung lustig lebendig federn Funken Häkchen verspielt Animationen ausschalten
search-go-festive = { setup-festive }
    .words = festlich Feiertage Neujahr Winter Schnee Weihnachten Schnee ausschalten entfernen
search-go-card = { setup-card-title }
    .words = grafikkarte grafik gpu nvidia geforce rtx intel amd radeon 3d flüssiger akku
search-go-parts = { setup-parts }
    .words = Download herunterladen langsam hängt bleibt stehen bricht ab lädt nicht in Teilen
search-go-folder = { more-folder }
    .words = Ordner öffnen .minecraft Explorer Dateien
search-go-tune = { settings-all-title }
    .words = Configs Config Mod-Optionen Shader-Einstellungen
search-go-tour = { setup-tour-title }
    .words = Hilfe wie benutzen Tipps Tutorial wo ist
search-go-play = Spielen
    .words = Spiel starten Launcher loslegen
search-go-check = Neu prüfen
    .words = erneut noch mal prüfen aktualisieren Mods prüfen
search-go-quiz = { quiz-title }
    .words = Fragebogen Auswahl aussuchen was installieren mit Mods spielen Startset Fabric NeoForge Loader Mods für Freunde Shader Karte
search-go-tips = { tour-tips }
    .words = Tipps Hinweise Einführung Rundgang Gruppen mehr Welt Karte
search-go-news = { tour-news }
    .words = Neuigkeiten Artikel Funktionen Bilder Version über das Programm
search-go-support = { support-title }
    .words = unterstützen helfen Stern GitHub Link weitersagen spenden Spende ko-fi kofi patreon idee vorschlag feedback
search-go-game = Spiel wählen
    .words = Spielversion Installation Launcher Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = KI künstliche Intelligenz claude chatgpt codex mcp verbinden
search-go-wait = { setup-wait-title }
    .words = warten Wartezeit Sekunden Timer Countdown löschen sofort Knopf nicht warten

search-at-tip = @ und der Name eines Mods: nur in diesem Mod suchen.
search-no-mod = Kein installierter Mod heißt „{ $name }“.
search-mod-nothing = In diesem Mod wurde nichts gefunden. Versuch ein anderes Wort.
