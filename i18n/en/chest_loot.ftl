# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = See what's inside
    .tip = Modivi works out the loot the same way the game will when it's opened.
chest_loot-fair = In fair play Modivi doesn't tell what lies in unopened containers. Switch fair play off with the “Fair play” button on the map.
# Suspicious sand or gravel.
chest_loot-unbrushed = Nobody has dug it out yet.

## What the game will put there
chest_loot-sealed = Not opened yet. When it's opened, this is what will be inside.
chest_loot-brushed = Dug out with a brush, it will give:
chest_loot-hover = When it's opened, inside will be:
# Under a thing the game will put there.
chest_loot-coming = Appears here when it's opened.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Will be: { $what }
chest_loot-nothing = When it's opened, it will be empty.
# The title's tip: $id, a loot table's name.
chest_loot-table = Loot table: { $id }
chest_loot-anyone = It doesn't matter who opens it: a player, a hopper or an explosion.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Counted without luck. If whoever opens it has the Luck effect, it will come out differently.
chest_loot-code = { $n ->
        [one] The mod { $mods } may add its own things here: they aren't shown, and then the rest will land in other slots.
       *[other] The mods { $mods } may add their own things here: they aren't shown, and then the rest will land in other slots.
    }
chest_loot-code-any = { $n ->
        [one] May differ: { $mods } changes loot with its code, and which containers can't be told from the files.
       *[other] May differ: { $mods } change loot with their code, and which containers can't be told from the files.
    }
chest_loot-rule = { $n ->
        [one] May differ: the table has a rule of the mod { $mods } that Modivi doesn't know.
       *[other] May differ: the table has rules of the mods { $mods } that Modivi doesn't know.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] The loot table { $tables } is written for old versions: the game skips some of its rules, and Modivi counts the same way.
       *[other] The loot tables { $tables } are written for old versions: the game skips some of their rules, and Modivi counts the same way.
    }
chest_loot-items = May differ: which enchantments a mod's item gets depends on its properties, and they aren't in the files.
chest_loot-map = Where the map leads, the game decides when it's opened. If there's no fitting place, there will be no map.
chest_loot-biome = May differ: the table looks at the biome, and the biome of this place can't be read.
chest_loot-opener = May differ: what comes out depends on who opens it.
chest_loot-world = May differ: what comes out depends on the world at the moment it's opened: the weather, the time, the structures.
chest_loot-odd = May differ: the table has a rule that Modivi counts differently from the game.
chest_loot-lost = { $n ->
        [one] { $n } more item won't fit: the game won't put it in.
       *[other] { $n } more items won't fit: the game won't put them in.
    }
chest_loot-loose = How the game lays this out in the slots can't be told in advance: a mod's container has its own number of slots.

## What is not known
chest_loot-seed = What's inside can't be told in advance: the game picks it when it's opened.
chest_loot-seed-brushed = What's in it can't be told in advance: the game picks it when it's dug out.
chest_loot-version = For Minecraft { $version } Modivi can't work out loot in advance yet.
# $id, a loot table's name.
chest_loot-missing = The loot table { $id } is neither in the game nor in the mods: most likely it will stay empty.
chest_loot-broken = Modivi couldn't read the loot table { $id }: what's inside can't be told here.
# $list, things' names.
chest_loot-could = It may hold: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] { $n } more container nobody has opened: see what's inside
       *[other] { $n } more containers nobody has opened: see what's inside
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Working out what lies in { $n } unopened container…
       *[other] Working out what lies in { $n } unopened containers…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }, not opened yet
chest_loot-place-brushed = Suspicious sand or gravel, not dug out yet
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = May differ
