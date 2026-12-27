# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Barrierefreiheit
access-about = Wie Modivi Text, Farben und Bewegung zeigt. „{ common-as-system }“ folgt den Einstellungen des Computers.

## The choices of a part ({ common-as-system } comes first)
access-on = An
access-off = Aus
# «Меньше движения»: always less motion, or never.
access-always = Immer
access-never = Nie

## The parts of the section
access-contrast = Kontrastmodus
    .text = Klare Farben: Text, Ränder und Symbole sind besser zu sehen.
# Under a part's choices, when the system has it on now.
access-contrast-system = Im System ist gerade hoher Kontrast an.
access-text = Textgröße
    .text = Alles im Fenster wird größer: Text, Knöpfe, Symbole.
    .keys = Auch mit den Tasten: { $key } mit Plus oder Minus; { $key } und 0 wie im System.
# $n: the system's text size in per cent.
access-text-system = Der Text im System ist größer als sonst: { $n } %.
access-calm = Weniger Bewegung
    .text = Fenster und Listen erscheinen sofort, ohne weiche Bewegungen.
access-calm-system = Im System sind die Animationseffekte gerade aus.
access-calm-playful = Schaltet auch die verspielten Animationen aus „{ setup-title }“ aus.
access-messages = Meldungen
    .text = Unten im Fenster erscheint eine Meldung, was getan wurde, mit dem Knopf „{ windows-undo }“.
access-stay = Meldungen verschwinden nicht von selbst
    .tip = Die Meldung bleibt, bis du „{ windows-toast-hide }“ drückst.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = So lange zeigen wie die Benachrichtigungen des Systems: { $n } { $n ->
        [one] Sekunde
       *[other] Sekunden
    }
access-reader = Screenreader
access-reader-windows = Modivi funktioniert mit Screenreadern: NVDA, JAWS, Sprachausgabe.
access-reader-mac = Modivi funktioniert mit dem Screenreader VoiceOver.
access-reader-linux = Modivi funktioniert mit dem Screenreader Orca.
access-reader-on = Gerade läuft ein Screenreader.

## The welcome, shown once when the system has something of it on
access-welcome-lead = Im System ist an:
# The tick under each thing the system has on.
access-welcome-use = In Modivi nutzen
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = In Modivi nutzen: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n } %
# $n: seconds.
access-welcome-notices = Benachrichtigungen bleiben länger: { $n } { $n ->
        [one] Sekunde
       *[other] Sekunden
    }
    .text = Auch die Meldungen von Modivi bleiben länger.
access-welcome-reader = Ein Screenreader läuft
access-welcome-later = All das kannst du später ändern: „{ main-nav-more }“ → „{ access-title }“
access-welcome-go = Weiter
