# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Dónde una tecla tiene varias acciones y cómo separarlas.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Espacio"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Una tecla hace varias cosas a la vez
       *[other] { $n } teclas hacen varias cosas a la vez
    }
    .text = Por ejemplo, { $key }: “{ $first }” y “{ $second }”. Si la pulsas en el juego, pasan las dos.
    .button = Cambiar teclas

## The screen
keys-title = Teclas
keys-about = Aquí ves dónde una tecla tiene varias acciones. Si pulsas una así en el juego, pasan todas a la vez.
keys-reading = Leyendo las opciones del juego…
keys-no-file = El juego aún no tiene sus propias opciones. Ábrelo una vez y aquí aparecerán sus teclas.
keys-all-good = Todas las teclas están separadas
    .text = Ninguna tecla tiene dos acciones a la vez.
# A caption over the cards. $n: how many keys.
keys-real = Se estorban · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } acción a la vez
       *[other] { $n } acciones a la vez
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = el juego
# An action and whose it is, in a list.
keys-action-of = “{ $action }” ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Botón del ratón { $n }
keys-change-button = Otra tecla
    .tip = Elegir otra tecla para esta acción
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = También en una tecla, pero no estorba · { $n }
    .text = Esto es a propósito. No hace falta cambiar nada.
keys-calm-game = Así funciona el propio juego: F3 abre la pantalla de depuración y, junto con otras teclas, hace mucho más.
keys-calm-sometimes = Una de ellas solo funciona en modo creativo o espectador, así que casi nunca se estorban.
keys-calm-held = Es una tecla de ayuda: el mod la puso a propósito donde ya tienes el dedo al agacharte o correr.
keys-calm-one-mod = Las dos acciones son del mismo mod: su autor lo pensó así. Normalmente una funciona en un menú y la otra en el mundo.
keys-calm-gone = Una de ellas es de un mod que ahora está desactivado o quitado. El juego olvidará su tecla por sí solo la próxima vez que se inicie sin él.
# The names of the game's own menus, as the game shows them.
keys-where = En el juego es “Opciones...” → “Controles...” → “Teclas...”. Lo que cambies aquí, el juego lo usará la próxima vez que se abra.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "el juego" or the mod's name).
keys-change = Nueva tecla para “{ $action }”
    .of = Nueva tecla para “{ $action }” ({ $whose })
    .text = Pulsa una tecla del teclado. También vale un botón del ratón: el central o uno lateral. Esc cancela.
keys-change-waiting = Esperando a que pulses una tecla…
keys-change-same = Es la misma tecla que tiene ahora.
keys-change-free = Esta tecla está libre.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Ya está ocupada: { $names }. Si la pulsas en el juego, pasarán las dos cosas.
       *[other] Ya está ocupada: { $names }. Si la pulsas en el juego, pasará todo a la vez.
    }
keys-change-free-keys = Teclas libres:
keys-change-keypad = ¿La pulsaste en el teclado numérico? Entonces elige esta:
keys-change-ok = Poner
keys-change-none = Sin tecla
    .tip = Quitar la tecla a esta acción del todo. Se puede recuperar en “{ history-title }”.
