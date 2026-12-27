# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Voir ce qu'il y a dedans
    .tip = Modivi calcule le butin comme le fera le jeu à l'ouverture.
chest_loot-fair = En fair-play, Modivi ne dit pas ce qu'il y a dans les conteneurs jamais ouverts. On désactive le fair-play avec le bouton « Fair-play » de la carte.
# Suspicious sand or gravel.
chest_loot-unbrushed = Personne ne l'a encore fouillé.

## What the game will put there
chest_loot-sealed = Pas encore ouvert. À l'ouverture, voici ce qu'il y aura dedans.
chest_loot-brushed = Fouillé au pinceau, il donnera :
chest_loot-hover = À l'ouverture, il y aura dedans :
# Under a thing the game will put there.
chest_loot-coming = Apparaîtra ici à l'ouverture.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Il y aura : { $what }
chest_loot-nothing = À l'ouverture, il sera vide.
# The title's tip: $id, a loot table's name.
chest_loot-table = Table de butin : { $id }
chest_loot-anyone = Peu importe qui l'ouvre : un joueur, un entonnoir ou une explosion.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Calculé sans chance. Si celui qui l'ouvre a l'effet Chance, le résultat sera différent.
chest_loot-code = { $n ->
        [one] Le mod { $mods } peut ajouter ici ses propres objets : ils ne sont pas montrés, et le reste ira alors dans d'autres cases.
       *[other] Les mods { $mods } peuvent ajouter ici leurs propres objets : ils ne sont pas montrés, et le reste ira alors dans d'autres cases.
    }
chest_loot-code-any = { $n ->
        [one] Peut différer : { $mods } change le butin par son code, et quels conteneurs, les fichiers ne le disent pas.
       *[other] Peut différer : { $mods } changent le butin par leur code, et quels conteneurs, les fichiers ne le disent pas.
    }
chest_loot-rule = { $n ->
        [one] Peut différer : la table a une règle du mod { $mods } que Modivi ne connaît pas.
       *[other] Peut différer : la table a des règles des mods { $mods } que Modivi ne connaît pas.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] La table de butin { $tables } est écrite pour d'anciennes versions : le jeu saute une partie de ses règles, et Modivi compte de même.
       *[other] Les tables de butin { $tables } sont écrites pour d'anciennes versions : le jeu saute une partie de leurs règles, et Modivi compte de même.
    }
chest_loot-items = Peut différer : les enchantements d'un objet de mod dépendent de ses propriétés, qui ne sont pas dans les fichiers.
chest_loot-map = Où mène la carte, le jeu le décide à l'ouverture. S'il ne trouve pas de lieu adapté, il n'y aura pas de carte.
chest_loot-biome = Peut différer : la table regarde le biome, et le biome de cet endroit est illisible.
chest_loot-opener = Peut différer : ce qui en sort dépend de qui l'ouvre.
chest_loot-world = Peut différer : ce qui en sort dépend du monde au moment de l'ouverture : météo, heure, structures.
chest_loot-odd = Peut différer : la table a une règle que Modivi calcule autrement que le jeu.
chest_loot-lost = { $n ->
        [one] { $n } objet de plus ne tiendra pas : le jeu ne le mettra pas.
       *[other] { $n } objets de plus ne tiendront pas : le jeu ne les mettra pas.
    }
chest_loot-loose = Comment le jeu le répartira dans les cases, on ne peut pas le savoir d'avance : le conteneur d'un mod a son propre nombre de cases.

## What is not known
chest_loot-seed = Ce qu'il y a dedans ne se sait pas d'avance : le jeu le choisira à l'ouverture.
chest_loot-seed-brushed = Ce qu'il contient ne se sait pas d'avance : le jeu le choisira quand on le fouillera.
chest_loot-version = Pour Minecraft { $version }, Modivi ne sait pas encore calculer le butin d'avance.
# $id, a loot table's name.
chest_loot-missing = La table de butin { $id } n'est ni dans le jeu ni dans les mods : il restera sans doute vide.
chest_loot-broken = Modivi n'a pas pu lire la table de butin { $id } : ce qu'il y a dedans ne peut pas être dit ici.
# $list, things' names.
chest_loot-could = Peut contenir : { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Encore { $n } conteneur jamais ouvert : voir ce qu'il y a dedans
       *[other] Encore { $n } conteneurs jamais ouverts : voir ce qu'il y a dedans
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Calcul de ce qu'il y a dans { $n } conteneur jamais ouvert…
       *[other] Calcul de ce qu'il y a dans { $n } conteneurs jamais ouverts…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name } : personne ne l'a encore ouvert
chest_loot-place-brushed = Sable ou gravier suspect : personne ne l'a encore fouillé
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Peut différer
