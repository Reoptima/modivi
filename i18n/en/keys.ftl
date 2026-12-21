# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Where one key has several actions, and how to set them apart.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Space"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] One key does several things at once
       *[other] { $n } keys do several things at once
    }
    .text = For example, { $key }: “{ $first }” and “{ $second }”. Press it in the game and both happen.
    .button = Change keys

## The screen
keys-title = Keys
keys-about = Here you can see where one key has several actions. Press such a key in the game and they all happen at once.
keys-reading = Reading the game's settings…
keys-no-file = The game has no settings of its own yet. Start it once, and its keys will show up here.
keys-all-good = All keys are apart
    .text = No key is taken by two actions at once.
# A caption over the cards. $n: how many keys.
keys-real = Getting in each other's way · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } action at once
       *[other] { $n } actions at once
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = the game
# An action and whose it is, in a list.
keys-action-of = “{ $action }” ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Mouse button { $n }
keys-change-button = Another key
    .tip = Pick another key for this action
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Also on one key, but that's fine · { $n }
    .text = This is done on purpose. Nothing needs changing.
keys-calm-game = That's how the game itself works: F3 opens the debug screen, and together with other keys it does a lot more.
keys-calm-sometimes = One of them works only in Creative or Spectator mode, so they rarely get in each other's way.
keys-calm-held = It's a helper key: the mod put it on purpose where your finger already is while you sneak or sprint.
keys-calm-one-mod = Both actions come from one mod: its author planned it this way. Usually one works in a menu and the other in the world.
keys-calm-gone = One of them belongs to a mod that is switched off or removed. The game forgets its key by itself the next time it starts without it.
# The names of the game's own menus, as the game shows them.
keys-where = In the game itself this is “Options...” → “Controls...” → “Key Binds...”. Whatever you change here, the game picks up the next time it starts.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "the game" or the mod's name).
keys-change = New key for “{ $action }”
    .of = New key for “{ $action }” ({ $whose })
    .text = Press a key on the keyboard. A mouse button works too: the middle one or a side one. Esc cancels.
keys-change-waiting = Waiting for you to press a key…
keys-change-same = That's the same key it has now.
keys-change-free = This key is free.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] It's already taken: { $names }. Press it in the game and both will happen.
       *[other] It's already taken: { $names }. Press it in the game and all of them will happen.
    }
keys-change-free-keys = Free keys:
keys-change-keypad = Pressed it on the number pad? Then take this one:
keys-change-ok = Set
keys-change-none = No key
    .tip = Take the key away from this action entirely. It can be brought back in “{ history-title }”.
