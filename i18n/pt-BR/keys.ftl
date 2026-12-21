# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Onde uma tecla tem várias ações e como separá-las.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Espaço"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Uma tecla faz várias coisas ao mesmo tempo
       *[other] { $n } teclas fazem várias coisas ao mesmo tempo
    }
    .text = Por exemplo, { $key }: “{ $first }” e “{ $second }”. Apertou no jogo, as duas acontecem.
    .button = Trocar teclas

## The screen
keys-title = Teclas
keys-about = Aqui dá para ver onde uma tecla tem várias ações. Apertou uma dessas no jogo, todas acontecem de uma vez.
keys-reading = Lendo as configurações do jogo…
keys-no-file = O jogo ainda não tem configurações próprias. Abra-o uma vez e as teclas dele aparecem aqui.
keys-all-good = Todas as teclas estão separadas
    .text = Nenhuma tecla tem duas ações ao mesmo tempo.
# A caption over the cards. $n: how many keys.
keys-real = Atrapalham umas às outras · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } ação ao mesmo tempo
       *[other] { $n } ações ao mesmo tempo
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = o jogo
# An action and whose it is, in a list.
keys-action-of = “{ $action }” ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Botão do mouse { $n }
keys-change-button = Outra tecla
    .tip = Escolher outra tecla para esta ação
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Também numa tecla só, mas não atrapalha · { $n }
    .text = Isso é de propósito. Não precisa mudar nada.
keys-calm-game = É assim no próprio jogo: F3 abre a tela de depuração e, junto com outras teclas, faz muito mais.
keys-calm-sometimes = Uma delas só funciona no modo criativo ou espectador, então quase nunca atrapalham.
keys-calm-held = É uma tecla de ajuda: o mod a colocou de propósito onde o dedo já fica quando você agacha ou corre.
keys-calm-one-mod = As duas ações são do mesmo mod: o autor pensou assim. Normalmente uma funciona num menu e a outra no mundo.
keys-calm-gone = Uma delas é de um mod que está desativado ou foi tirado. O jogo esquece a tecla dele sozinho na próxima vez que abrir sem ele.
# The names of the game's own menus, as the game shows them.
keys-where = No próprio jogo é “Opções...” → “Controles...” → “Atalhos...”. O que você mudar aqui, o jogo usa na próxima vez que abrir.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "o jogo" or the mod's name).
keys-change = Nova tecla para “{ $action }”
    .of = Nova tecla para “{ $action }” ({ $whose })
    .text = Aperte uma tecla do teclado. Botão do mouse também vale: o do meio ou um lateral. Esc cancela.
keys-change-waiting = Esperando você apertar uma tecla…
keys-change-same = É a mesma tecla de agora.
keys-change-free = Esta tecla está livre.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Ela já está ocupada: { $names }. Apertou no jogo, as duas coisas acontecem.
       *[other] Ela já está ocupada: { $names }. Apertou no jogo, tudo acontece de uma vez.
    }
keys-change-free-keys = Teclas livres:
keys-change-keypad = Apertou no teclado numérico? Então escolha esta:
keys-change-ok = Colocar
keys-change-none = Sem tecla
    .tip = Tirar a tecla desta ação de vez. Dá para trazer de volta em “{ history-title }”.
