# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Gdzie na jednym klawiszu jest kilka akcji i jak je rozdzielić.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Spacja"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Jeden klawisz robi kilka rzeczy naraz
        [few] { $n } klawisze robią kilka rzeczy naraz
       *[many] { $n } klawiszy robi kilka rzeczy naraz
    }
    .text = Na przykład { $key }: „{ $first }” i „{ $second }”. Naciśniesz go w grze — stanie się jedno i drugie.
    .button = Zmień klawisze

## The screen
keys-title = Klawisze
keys-about = Tu widać, gdzie jeden klawisz ma kilka akcji. Naciśniesz taki w grze — wszystkie zadziałają naraz.
keys-reading = Czytam ustawienia gry…
keys-no-file = Gra nie ma jeszcze własnych ustawień. Uruchom ją raz, a jej klawisze pojawią się tutaj.
keys-all-good = Wszystkie klawisze są rozdzielone
    .text = Żaden klawisz nie ma dwóch akcji naraz.
# A caption over the cards. $n: how many keys.
keys-real = Przeszkadzają sobie · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } akcja naraz
        [few] { $n } akcje naraz
       *[many] { $n } akcji naraz
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = gra
# An action and whose it is, in a list.
keys-action-of = „{ $action }” ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Przycisk myszy { $n }
keys-change-button = Inny klawisz
    .tip = Wybierz inny klawisz dla tej akcji
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Też na jednym klawiszu, ale to nie przeszkadza · { $n }
    .text = Tak jest celowo. Nic nie trzeba zmieniać.
keys-calm-game = Tak działa sama gra: F3 otwiera ekran debugowania, a razem z innymi klawiszami robi jeszcze wiele innych rzeczy.
keys-calm-sometimes = Jedna z nich działa tylko w trybie kreatywnym albo widza, więc rzadko sobie przeszkadzają.
keys-calm-held = To klawisz pomocniczy: mod celowo położył go tam, gdzie i tak trzymasz palec, kiedy się skradasz albo biegniesz.
keys-calm-one-mod = Obie akcje są z jednego moda: tak zaplanował jego autor. Zwykle jedna działa w menu, a druga w świecie.
keys-calm-gone = Jedna z nich należy do moda, który jest teraz wyłączony albo usunięty. Gra sama zapomni jego klawisz, gdy następnym razem uruchomi się bez niego.
# The names of the game's own menus, as the game shows them.
keys-where = W samej grze to „Ustawienia…” → „Sterowanie…” → „Przypisane klawisze…”. Co zmienisz tutaj, gra weźmie przy następnym uruchomieniu.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "gra" or the mod's name).
keys-change = Nowy klawisz dla „{ $action }”
    .of = Nowy klawisz dla „{ $action }” ({ $whose })
    .text = Naciśnij klawisz na klawiaturze. Przycisk myszy też się nada: środkowy albo boczny. Esc — anuluj.
keys-change-waiting = Czekam, aż naciśniesz klawisz…
keys-change-same = To ten sam klawisz co teraz.
keys-change-free = Ten klawisz jest wolny.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Jest już zajęty: { $names }. Naciśniesz go w grze — stanie się jedno i drugie.
       *[other] Jest już zajęty: { $names }. Naciśniesz go w grze — wszystko stanie się naraz.
    }
keys-change-free-keys = Wolne klawisze:
keys-change-keypad = Wciśnięty na klawiaturze numerycznej? To wybierz ten:
keys-change-ok = Ustaw
keys-change-none = Bez klawisza
    .tip = Całkiem zabrać tej akcji klawisz. Można go przywrócić w oknie „{ history-title }”.
