world_things-group-things = Items
world_things-group-traders = Traders
world_things-group-mobs = Mobs
world_things-with = { $name } ({ $what })
world_things-named = { $name } ({ $kind })
world_things-count = { $n } · { $places ->
        [one] { $places } place
       *[other] { $places } places
    }
world_things-traders = { $n ->
        [one] { $n } trader
       *[other] { $n } traders
    }
world_things-at-player = With { $name }
world_things-at-ender = { $name }’s ender chest
world_things-at-ground = On the ground
world_things-at-mob = On a mob: { $name }
world_things-at-trader = { $work }, { $level }
world_things-at-zombie = Zombie: { $work }, { $level }
world_things-place-n = { $place }: { $n }
world_things-deep = It is inside another item: a shulker box, a bundle or a backpack.
world_things-to-map = On the map
world_things-to-3d = In 3D
world_things-open = Open
world_things-goods = Trades
world_things-lit = { $name } · { $n }
world_things-here = Places here: { $n }
world_things-click = Click to open
world_things-gone = It is not here any more

world_things-ride-speed = { $whole }.{ $tenth } blocks/s
world_things-ride-jump = { $whole }.{ $tenth } blocks
world_things-ride-bag = { $n } { $n ->
    [one] slot
   *[other] slots
}
world_things-ride-speed-run = { $speed }, running { $run }
world_things-ride-line-jump = jump { $jump }
world_things-ride-line-health = health { $n }
world_things-ride-line-bag = bag { $bag }
world_things-ride-speed-label = Speed
world_things-ride-jump-label = Jump
    .tip = How high a full jump goes. A wall a little lower can be cleared, but only on the way down.
world_things-ride-health-label = Health
world_things-ride-bag-label = Bag
world_things-ride-best = The bar shows how close it is to the best in the game: { $best }
world_things-ride-llama = Llamas can't be steered, so they have no speed or jump
world_things-ride-meter = { $what }: { $value } of { $best }
world_things-ride-value = { $what }: { $value }
world_things-ride-first = First:
world_things-ride-near = nearest
world_things-ride-fast = fastest
world_things-ride-high = best jumpers
world_things-ride-roomy = roomiest
world_things-ride-order = First: { $way }
