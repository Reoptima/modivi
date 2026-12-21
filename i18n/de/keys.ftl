# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Wo auf einer Taste mehrere Aktionen liegen und wie man sie trennt.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Leertaste"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Eine Taste macht mehrere Dinge auf einmal
       *[other] { $n } Tasten machen mehrere Dinge auf einmal
    }
    .text = Zum Beispiel { $key }: „{ $first }“ und „{ $second }“. Drückst du sie im Spiel, passiert beides.
    .button = Tasten ändern

## The screen
keys-title = Tasten
keys-about = Hier siehst du, wo auf einer Taste mehrere Aktionen liegen. Drückst du so eine im Spiel, passieren alle auf einmal.
keys-reading = Ich lese die Einstellungen des Spiels …
keys-no-file = Das Spiel hat noch keine eigenen Einstellungen. Starte es einmal, dann erscheinen hier seine Tasten.
keys-all-good = Alle Tasten sind getrennt
    .text = Auf keiner Taste liegen zwei Aktionen gleichzeitig.
# A caption over the cards. $n: how many keys.
keys-real = Stören sich gegenseitig · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } Aktion auf einmal
       *[other] { $n } Aktionen auf einmal
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = das Spiel
# An action and whose it is, in a list.
keys-action-of = „{ $action }“ ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Maustaste { $n }
keys-change-button = Andere Taste
    .tip = Eine andere Taste für diese Aktion wählen
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Auch auf einer Taste, aber das stört nicht · { $n }
    .text = Das ist Absicht. Hier muss nichts geändert werden.
keys-calm-game = So ist das Spiel selbst gebaut: F3 öffnet den Debug-Bildschirm und macht zusammen mit anderen Tasten noch viel mehr.
keys-calm-sometimes = Eine davon wirkt nur im Kreativ- oder Zuschauermodus, deshalb stören sie sich kaum.
keys-calm-held = Das ist eine Helfertaste: Der Mod hat sie absichtlich dorthin gelegt, wo dein Finger beim Schleichen oder Sprinten sowieso liegt.
keys-calm-one-mod = Beide Aktionen stammen aus demselben Mod: Sein Autor hat das so geplant. Meist wirkt eine im Menü und die andere in der Welt.
keys-calm-gone = Eine davon gehört zu einem Mod, der gerade aus oder entfernt ist. Das Spiel vergisst seine Taste von selbst, wenn es das nächste Mal ohne ihn startet.
# The names of the game's own menus, as the game shows them.
keys-where = Im Spiel selbst ist das „Optionen …“ → „Steuerung …“ → „Tastenbelegung …“. Was du hier änderst, übernimmt das Spiel beim nächsten Start.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "das Spiel" or the mod's name).
keys-change = Neue Taste für „{ $action }“
    .of = Neue Taste für „{ $action }“ ({ $whose })
    .text = Drück eine Taste auf der Tastatur. Eine Maustaste geht auch: die mittlere oder eine seitliche. Esc bricht ab.
keys-change-waiting = Ich warte darauf, dass du eine Taste drückst …
keys-change-same = Das ist dieselbe Taste wie jetzt.
keys-change-free = Diese Taste ist frei.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Sie ist schon belegt: { $names }. Drückst du sie im Spiel, passiert beides.
       *[other] Sie ist schon belegt: { $names }. Drückst du sie im Spiel, passiert alles auf einmal.
    }
keys-change-free-keys = Freie Tasten:
keys-change-keypad = Auf dem Ziffernblock gedrückt? Dann nimm diese:
keys-change-ok = Übernehmen
keys-change-none = Keine Taste
    .tip = Dieser Aktion die Taste ganz wegnehmen. Unter „{ history-title }“ lässt sie sich zurückholen.
