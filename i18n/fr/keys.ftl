# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Où une touche a plusieurs actions, et comment les séparer.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Espace"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Une touche fait plusieurs choses à la fois
       *[other] { $n } touches font plusieurs choses à la fois
    }
    .text = Par exemple, { $key } : « { $first } » et « { $second } ». Appuie dessus en jeu, et les deux se produisent.
    .button = Changer les touches

## The screen
keys-title = Touches
keys-about = Ici, tu vois où une touche a plusieurs actions. Appuie sur une telle touche en jeu, et toutes se produisent à la fois.
keys-reading = Lecture des réglages du jeu…
keys-no-file = Le jeu n'a pas encore ses propres réglages. Lance-le une fois, et ses touches apparaîtront ici.
keys-all-good = Toutes les touches sont séparées
    .text = Aucune touche n'a deux actions à la fois.
# A caption over the cards. $n: how many keys.
keys-real = Se gênent entre elles · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = { $n ->
        [one] { $n } action à la fois
       *[other] { $n } actions à la fois
    }
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = le jeu
# An action and whose it is, in a list.
keys-action-of = « { $action } » ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Bouton de souris { $n }
keys-change-button = Autre touche
    .tip = Choisir une autre touche pour cette action
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Aussi sur une seule touche, mais ça ne gêne pas · { $n }
    .text = C'est voulu. Rien à changer.
keys-calm-game = C'est le jeu lui-même qui fonctionne ainsi : F3 ouvre l'écran de débogage et, avec d'autres touches, fait bien plus.
keys-calm-sometimes = L'une d'elles ne marche qu'en mode Créatif ou Spectateur, donc elles se gênent rarement.
keys-calm-held = C'est une touche d'aide : le mod l'a placée exprès là où ton doigt est déjà quand tu te faufiles ou cours.
keys-calm-one-mod = Les deux actions viennent du même mod : son auteur l'a voulu ainsi. Souvent, l'une marche dans un menu et l'autre dans le monde.
keys-calm-gone = L'une d'elles vient d'un mod désactivé ou retiré. Le jeu oubliera sa touche tout seul au prochain lancement sans lui.
# The names of the game's own menus, as the game shows them.
keys-where = Dans le jeu, c'est « Options... » → « Contrôles... » → « Assignation des touches... ». Ce que tu changes ici, le jeu le prendra en compte à son prochain lancement.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "le jeu" or the mod's name).
keys-change = Nouvelle touche pour « { $action } »
    .of = Nouvelle touche pour « { $action } » ({ $whose })
    .text = Appuie sur une touche du clavier. Un bouton de souris marche aussi : celui du milieu ou un latéral. Échap annule.
keys-change-waiting = J'attends que tu appuies sur une touche…
keys-change-same = C'est la même touche qu'actuellement.
keys-change-free = Cette touche est libre.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Elle est déjà prise : { $names }. Appuie dessus en jeu, et les deux se produiront.
       *[other] Elle est déjà prise : { $names }. Appuie dessus en jeu, et tout se produira à la fois.
    }
keys-change-free-keys = Touches libres :
keys-change-keypad = Tu as appuyé sur le pavé numérique ? Alors prends celle-ci :
keys-change-ok = Choisir
keys-change-none = Aucune touche
    .tip = Retirer complètement la touche de cette action. On peut la remettre dans « { history-title } ».
