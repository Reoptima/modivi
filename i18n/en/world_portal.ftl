# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portals
    .tip = Portals to the Nether and back. The number on the right is how many there are. Click a portal on the map to see where it leads.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portal to the Nether
        [overworld] Portal to the Overworld
       *[other] Nether portal
    }
world_portal-looking = Looking where the portal leads…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] Its pair in the Nether: near x { $x }, z { $z }
       *[overworld] Its pair in the Overworld: near x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = A portal is already there: x { $x }, z { $z }. The game will take you to it
world_portal-none = No portal near there: the game will build a new one
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Nobody has been to the Nether yet. When you step into this portal, the game will build its pair near x { $x }, z { $z }
       *[overworld] Nobody has been to the Overworld yet. When you step into this portal, the game will build its pair near x { $x }, z { $z }
    }
world_portal-show = Show
    .tip = { $to ->
        [nether] Open the Nether at this place
       *[overworld] Open the Overworld at this place
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] In the Nether this place is near x { $x }, z { $z }
       *[overworld] In the Overworld this place is near x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] A portal from the Overworld leads here
       *[nether] A portal from the Nether leads here
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = The game looks for a portal here: { $n } { $n ->
        [one] block
       *[other] blocks
    } each way
world_portal-taken = The game will take you to this portal

## More of a portal in a chunk's card
world_portal-gone = The portal is no longer here: it was broken after Modivi read the map.
world_portal-one = Portal at x { $x }, y { $y }, z { $z }
world_portal-unseen = The game does not see this portal: the world's records have no entry for it. This happens after the world was edited by programs. Put it out and light it again, and the game will see it.
world_portal-either = Two portals are equally near there: the game will take either of them
world_portal-depends = It depends on where you stand in the portal:
# $end: west, east, north, south, some. $what: place, own, portal, either, new.
world_portal-way = { $end ->
        [west] at the west edge:
        [east] at the east edge:
        [north] at the north edge:
        [south] at the south edge:
       *[some] in one part:
    } { $what ->
        [place] to the portal at the place
        [own] to your new portal
        [portal] to the portal at x { $x }, y { $y }, z { $z }
        [either] to one of two equally near portals at x { $x }, y { $y }, z { $z }
       *[new] the game will build a new one at x { $x }, z { $z }
    }
world_portal-mine = Will break
world_portal-mine-place = Your portal
world_portal-mine-new = Your new portal

## «Где строить портал», the planner
world_portal-plan = Where to build a portal
    .tip = Shows where to build a portal so that it leads there and back, as one pair
world_portal-plan-off = Nether portals lead only between the Overworld and the Nether: Modivi doesn't cover the End or dimensions added by mods
world_portal-done = Done
    .tip = Close “{ world_portal-plan }” (Esc)
world_portal-at = { $side ->
        [nether] Portal in the Nether
       *[overworld] Portal in the Overworld
    }
world_portal-field = { $of ->
        [own] Your new portal, { $k }
       *[place] Place, { $k }
    }
world_portal-field-y = The height of your feet in the portal (the opening's bottom row), as Y on the F3 screen
world_portal-copy = Copy
world_portal-copied = Copied
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Or pick a portal
world_portal-pick-row = x { $x }, z { $z }: { $n } { $n ->
        [one] block
       *[other] blocks
    }
world_portal-ready = Existing portal { $w } × { $h }, along { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] From the player: { $nether } { $nether ->
                [one] block
               *[other] blocks
            } through the Nether; in the Overworld that is { $walk }
           *[spawn] From the world spawn: { $nether } { $nether ->
                [one] block
               *[other] blocks
            } through the Nether; in the Overworld that is { $walk }
        }
       *[overworld] { $from ->
            [player] From the player: { $walk } { $walk ->
                [one] block
               *[other] blocks
            } on foot, or about { $nether } through the Nether
           *[spawn] From the world spawn: { $walk } { $walk ->
                [one] block
               *[other] blocks
            } on foot, or about { $nether } through the Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] In the Nether
       *[overworld] In the Overworld
    }
world_portal-build = Build the portal here: x { $x }, y { $y }, z { $z }
world_portal-square = [Where the game looks](term-portal-search): a { $n } × { $n } square around this point, at any height
world_portal-empty = No portals here: the game will build a new one next to the point
world_portal-row = Portal at x { $x }, y { $y }, z { $z }: { $n } { $n ->
        [one] block
       *[other] blocks
    } { $to ->
        [place] from the place
       *[point] from the point
    }{ $taken ->
        [yes] , the game will take it
       *[no] {""}
    }
world_portal-break = Will break
    .tip = Counts as if this portal were not there, and tells how to remove it
world_portal-own = Will build my own here
    .tip = Adds a new 2 × 3 portal in a 4 × 5 frame at this point to the plan. Move it with the fields or “{ world_portal-own-elsewhere }”.
world_portal-along = Along { $axis }
world_portal-floor-fair = Nobody has been there yet: in fair play Modivi does not show what floor is there
world_portal-floor-here = Stands on the floor: Y { $y }
world_portal-floor = Floor nearby: Y { $y }, { $n } { $way ->
        [higher] higher
       *[lower] lower
    } than the point
world_portal-floor-set = Put it on the floor
world_portal-floor-none = No floor near the point
world_portal-lava = There is lava under this place
world_portal-show-there = { $side ->
        [nether] Show in the Nether
       *[overworld] Show in the Overworld
    }
world_portal-show-place = Show the place
world_portal-failed = Could not read the world: will try again
world_portal-to-there = There: { $what ->
        [place] to the portal at the place
        [own] to your new portal
        [portal] to the portal at x { $x }, y { $y }, z { $z }
        [either] to one of two equally near portals at x { $x }, y { $y }, z { $z }
       *[new] the game will build a new one at x { $x }, z { $z }
    }
world_portal-to-there-depends = There: it depends on where you stand in the portal
world_portal-back-from = From the portal at x { $x }, y { $y }, z { $z }:
world_portal-back = Back: { $what ->
        [place] right here, the pair matches
        [own] to your new portal: this is a [one-way portal](term-portal-one-way)
        [portal] to the portal at x { $x }, y { $y }, z { $z }: this is a [one-way portal](term-portal-one-way)
        [either] to one of two equally near portals at x { $x }, y { $y }, z { $z }: this may be a [one-way portal](term-portal-one-way)
       *[new] the game will build a new one at x { $x }, z { $z }: this is a [one-way portal](term-portal-one-way)
    }
world_portal-back-depends = Back: it depends on where you stand in the portal
world_portal-pair-ok = The pair matches
world_portal-fix-build = For the pair to match, build your portal exactly at x { $x }, y { $y }, z { $z }
world_portal-fix-break = For the pair to match, break the portal { $side ->
        [nether] in the Nether
       *[overworld] in the Overworld
    } at x { $x }, y { $y }, z { $z }
world_portal-fix-none = One step will not make a pair: try another place or break portals nearby
world_portal-changes = What else changes:
world_portal-change = { $side ->
        [nether] The portal in the Nether
       *[overworld] The portal in the Overworld
    } at x { $x }, z { $z } will lead { $will ->
        [place] to the portal at the place
        [own] to your new portal
        [portal] to the portal at x { $wx }, z { $wz }
        [new] to a new portal the game builds
       *[some] to different places, depending on where you stand
    }, not { $was ->
        [place] to the portal at the place
        [own] to your new portal
        [portal] to the portal at x { $ox }, z { $oz }
        [new] to a new portal the game would build
       *[some] to different places
    }
world_portal-note = Break the portal { $side ->
        [nether] in the Nether
       *[overworld] in the Overworld
    } at x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] A portal at x { $px }, z { $pz } leads to it now
        [here] { $n } { $n ->
            [one] block
           *[other] blocks
        } from the place
       *[near] { $n } { $n ->
            [one] block
           *[other] blocks
        } from the point your portal leads to
    }
world_portal-note-take = Take Flint and Steel or a Fire Charge and 10 blocks of Obsidian. If you break the portal on the other side, there is no way back until you light a new one.
world_portal-note-pick = A Diamond Pickaxe or a Netherite Pickaxe breaks the frame fastest — about 9 seconds a block; an Iron Pickaxe takes about 40 seconds, a bare hand about 4 minutes. Break any frame block except a corner.
world_portal-note-order = First build and light your portal, then break this one: that way there is always a way back.
world_portal-saved = Everything is as of the world's last save. Only the Overworld and the Nether are covered: Modivi doesn't look at the End or dimensions added by mods.
world_portal-live = The game is open: it saves the world every 5 minutes, and in single player also when paused (Esc). A portal you have just lit or broken shows up in Modivi after a save.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = One portal
world_portal-mode-road = Road through the Nether
    .tip = Two places in the Overworld and the road between them through the Nether: where to build the portals, how far to go and which way
world_portal-route-end = { $n ->
        [1] From
       *[other] To
    }
world_portal-route-at = { $built ->
        [yes] portal at x { $x }, y { $y }, z { $z }
       *[no] new portal at x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = More
    .tip = Open this place in “{ world_portal-mode-one }”: the portals nearby, “{ world_portal-break }”, the floor, what to take with you
world_portal-route-of = Place { $n } of the road through the Nether
world_portal-route-pair = { $how ->
        [ok] The pair matches: in the Nether, at x { $x }, y { $y }, z { $z }
        [own] The pair matches: in the Nether, your new portal at x { $x }, y { $y }, z { $z }
        [new] No portal in the Nether yet: the game will build one within 16 blocks of x { $x }, y { $y }, z { $z }. Exactly where can't be told in advance
        [cross] The pair does not match: in the Nether the game will take you to the portal of place { $other } at x { $x }, y { $y }, z { $z }
        [cross-back] The pair does not match: on the way back the game takes you to place { $other }
        [back] The pair does not match: on the way back the game takes you to the portal at x { $x }, y { $y }, z { $z }. This is a [one-way portal](term-portal-one-way)
        [back-new] The pair does not match: on the way back the game builds a new portal at x { $x }, z { $z }. This is a [one-way portal](term-portal-one-way)
        [either] In the Nether, one of two equally near portals at x { $x }, y { $y }, z { $z }: which one the game takes can't be told in advance
       *[depends] Where the portal leads depends on where you stand in it: see “{ world_portal-route-details }”
    }
world_portal-route-passed = { $far ->
        [yes] The game will not find your new portal: it is more than 16 blocks from the point x { $x }, z { $z }
       *[no] The game will not take your new portal: the portal at x { $x }, y { $y }, z { $z } is nearer to the point
    }
world_portal-route-cross = The ends will mix up: the squares where the game looks for the portals of places 1 and 2 in the Nether overlap.
world_portal-route-fragile = The search squares of places 1 and 2 in the Nether overlap. While the portal of place { $n } stands in the Nether, the pairs match. If you break it, place { $n } will lead to the portal of place { $other }.
world_portal-route-edge = { $way ->
        [there] The point of place { $n } in the Nether runs into the world border: the game will keep it at the edge.
       *[back] The way back from place { $n } runs into the world border: the game will keep the point at the edge, and the pair may not match.
    }
world_portal-route-title = The road in the Nether
world_portal-route-straight = Straight: { $n } { $n ->
        [one] block
       *[other] blocks
    } { $dir ->
        [n] north
        [ne] northeast
        [e] east
        [se] southeast
        [s] south
        [sw] southwest
        [w] west
       *[nw] northwest
    }
    .tip = Turn so that the first number in the Facing line of the F3 screen is about { $yaw }. On the way back, about { $back }.
world_portal-route-height = { $way ->
        [up] { $n } up
        [down] { $n } down
       *[flat] Level
    }: the portals in the Nether are at height { $a } and { $b }
world_portal-route-height-unknown = The road's height will be known once the portals in the Nether are there
world_portal-route-axes = Along x and z: { $n } { $n ->
        [one] block
       *[other] blocks
    }: { $xdir ->
        [e] east
       *[w] west
    } to x { $x }, then { $zdir ->
        [s] south
       *[n] north
    } to z { $z }
world_portal-route-compare = Through the Nether it is { $k } times shorter: straight through the Overworld it is { $w } { $w ->
        [one] block
       *[other] blocks
    }
world_portal-route-compare-not = { $way ->
        [little] Through the Nether it is only a little shorter
       *[not] Through the Nether it is not shorter
    }: straight through the Overworld it is { $w } { $w ->
        [one] block
       *[other] blocks
    }
world_portal-route-run = Running: about { $fast } { $fastm ->
        [yes] { $fast ->
            [one] minute
           *[other] minutes
        }
       *[no] { $fast ->
            [one] second
           *[other] seconds
        }
    } instead of { $slow } { $slowm ->
        [yes] { $slow ->
            [one] minute
           *[other] minutes
        }
       *[no] { $slow ->
            [one] second
           *[other] seconds
        }
    }
world_portal-route-both = For both pairs to match for sure, build your own portals in the Nether right at the points.
world_portal-route-build-both = Will build both
world_portal-route-over = { $n } { $n ->
        [one] block
       *[other] blocks
    } through the Overworld
world_portal-route-overlap = The squares overlap
world_portal-route-ok = Both pairs match
world_portal-route-bad = Place { $n }: the pair does not match

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Set place 1: where you set off
           *[other] Set place 2: where you are going
        }
        [point-again] { $n ->
            [1] Move place 1: where you set off
           *[other] Move place 2: where you are going
        }
        [place] Set the portal's place
        [place-again] Move the portal's place
        [own] { $side ->
            [nether] Set your own portal in the Nether
           *[overworld] Set your own portal in the Overworld
        }
       *[point-own] Set your own portal of place { $n } in the Nether
    }
world_portal-put-how = { $how ->
        [map] Click the map or a portal.
        [keys] The arrows move the map, Enter sets it at the cross in the middle.
        [square] Click inside the square: the game will find it there.
        [block] Click a block.
        [aim] Aim the cross at a block and click, or press Enter.
       *[catch] Click the view to look around with the mouse. Then aim the cross at a block and click. Or press Enter right away: the block in the middle.
    } { $esc ->
        [mouse] Esc lets the mouse go.
        [again] Esc keeps it as it was.
       *[off] Esc cancels.
    }
world_portal-put-elsewhere = { $what ->
        [point] The places of the road are set in the Overworld.
        [place] { $side ->
            [nether] This place is in the Nether.
           *[overworld] This place is in the Overworld.
        }
       *[own] { $side ->
            [nether] Your own portal is set in the Nether.
           *[overworld] Your own portal is set in the Overworld.
        }
    }
world_portal-put-here = { $at ->
        [portal] Here: the portal at x { $x }, y { $y }, z { $z }
        [gem] Here: the portal in the chunk at x { $x }, z { $z }
        [solid] Here: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Here: x { $x }, y { $y }, z { $z }
       *[block] Here: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Left as it was
       *[no] Nothing was set
    }
world_portal-again = Move
world_portal-put-start = Set
world_portal-player = At the player
    .tip = Where the player was when the world was last saved
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = By coordinates
world_portal-typed = Coordinate { $k }
world_portal-own-elsewhere = Set it elsewhere
world_portal-own-at-point = At the point x { $x }, z { $z }
world_portal-place-word = The portal's place
world_portal-route-state = { $state ->
        [put] setting
        [again] moving
        [wait] after place { $n }
       *[none] not set
    }
world_portal-route-later = The road appears once both places are set.
world_portal-route-own = Your own portal in the Nether · setting
world_portal-route-badge = { $n ->
        [1] Place 1, where you set off. Click to move it.
       *[other] Place 2, where you are going. Click to move it.
    }
world_portal-route-click = To move a place: “{ world_portal-again }” in the card, or a click on its badge on the map. Chunk cards come back when you press “{ world_portal-done }”.
world_portal-click = To move the place or your own portal, use the buttons in the card. Chunk cards come back when you press “{ world_portal-done }”.
