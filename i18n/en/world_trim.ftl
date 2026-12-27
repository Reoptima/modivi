# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Goes when trimmed
world_trim-here-picked = Goes: marked by hand
world_trim-here-important = Goes: marked by hand, though something important is here
world_trim-here-pinned = Stays: pinned by hand
world_trim-here-guarded = Stays: something important is near
world_trim-here-stays = { $n ->
        [0] Stays: nothing is removed by time
       *[other] Stays: players were here longer than { $n } min
    }
world_trim-here-recent = Stays: someone was here lately
world_trim-here-played = Stays: no farther than { $n } { $n ->
        [one] chunk
       *[other] chunks
    } from where players stayed
world_trim-here-finished = Stays: the game finished this place
world_trim-here-unreadable = Stays: it could not be read

## The ways to trim
world_trim-ways = How to trim
world_trim-way-gentle = Gentle
    .text = Only the unfinished edges of the world, which the game began and left.
world_trim-way-usual = Normal
    .text = Where players were less than { $minutes } min, farther than { $margin } { $margin ->
        [one] chunk
       *[other] chunks
    } from where they stayed. Keeps { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } around anything important.
world_trim-way-strong = Strong
    .text = Where players were less than { $minutes } min. Keeps { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } around anything important.
world_trim-way-stronger = Very strong
    .text = Where players were less than { $minutes } min. Keeps { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } around anything important.
world_trim-way-own = Custom
    .text = As set under “{ world_trim-tune }”.
world_trim-tune = Adjust
world_trim-tune-edges = With “{ world_trim-way-gentle }”, time and age do not count: only the unfinished edges go.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = This chunk stays, whatever the rules say
world_trim-card-cut = { world_trim-tool-cut }
    .tip = This chunk goes, even if the rules keep it
world_trim-card-rules = As the rules decide
    .tip = Goes or stays, as the rules above decide

## Trimming
world_trim-title = Trimming the land
    .text = Takes out of the world the places where players hardly were, and the world gets smaller. If someone goes there later, the game makes these places again, as they were before any player came.
world_trim-time = { $n ->
        [0] Remove nothing by time
       *[other] Remove where players were less than { $n } min
    }
world_trim-radius = Leave alone around players, beds, marks and things worth keeping: { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ({ $blocks } blocks)
    .tip = A chunk is a 16 × 16 block piece of the world. Chests and barrels keep only their own chunk.
world_trim-margin = { $n ->
        [0] No margin around where players stayed
       *[other] Keeps { $n } { $n ->
            [one] chunk
           *[other] chunks
        } around where players stayed
    }
    .tip = Places where players spent at least the time above. The land around them can be seen from there, and the game and mods make it around a player anyway. Unfinished edges go here too.
world_trim-margin-from = { $who ->
        [mod] { $name } makes land up to { $far } { $far ->
                [one] chunk
               *[other] chunks
            } around a player.
        [lan] { $name } makes land up to { $far } { $far ->
                [one] chunk
               *[other] chunks
            } around a player when the world is opened with “Open to LAN” or runs on a server.
       *[game] The game makes land up to { $far } { $far ->
                [one] chunk
               *[other] chunks
            } around a player: that is its “Render Distance” setting.
    }
world_trim-opened = Keep opened chests
    .tip = Places where someone only opened a chest and left. Untick it and they may go too: closed chests will be there again.
world_trim-age = { $n ->
        [0] No matter when someone was there last
        [7] And where nobody was for a week
        [30] And where nobody was for a month
        [90] And where nobody was for three months
        [180] And where nobody was for half a year
        [365] And where nobody was for a year
       *[other] And where nobody was for { $n } days
    }
    .tip = Places where someone was lately stay, even if they spent little time there.
world_trim-all = In every dimension
    .tip = { world_trim-ask-all }
world_trim-hand = Mark by hand
    .text = Choose “{ world_trim-tool-keep }” or “{ world_trim-tool-cut }” and move the mouse over the map. Or click a chunk and decide in its card.
world_trim-tool-look = Look
world_trim-tool-keep = Keep
world_trim-tool-cut = Remove
world_trim-tool-erase = Erase marks
world_trim-brush = Brush:
world_trim-brush-frame = Frame
    .tip = Drag a frame or click two corners. With the keyboard, press Enter at each corner. Arrows move the centre by one chunk. Esc cancels the first corner.
world_trim-hand-count = Pinned: { $keep }, to remove by hand: { $cut }
world_trim-hand-clear = Clear the marks
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Undo
    .tip = Undo: { $step }
    .none = Nothing to undo.
world_trim-redo = Redo
    .tip = Redo: { $step }
    .none = Nothing to redo.
    .keys = { $redo } or { $also }
world_trim-undone = Undone: { $step }
world_trim-redone = Redone: { $step }
world_trim-undo-trimmed = The trim is already written to the world: undo it in “{ history-title }”.
# A step; $n: the chunks it changed.
world_trim-step-keep = “{ world_trim-tool-keep }” on { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-cut = “{ world_trim-tool-cut }” on { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-erase = “{ world_trim-tool-erase }” on { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-rules = “{ world_trim-card-rules }” on { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-clear = “{ world_trim-hand-clear }”
world_trim-step-spare = “{ world_trim-spare }” on { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = “{ $way }”
world_trim-step-tune = a change in “{ world_trim-tune }”
world_trim-key-stays = Stays
world_trim-key-goes = Goes
world_trim-key-guarded = Stays: something important is near
world_trim-key-pinned = Pinned by hand
world_trim-key-picked = Remove by hand
world_trim-key-important = Remove by hand, but something important is there
world_trim-plan-chunks = { $n } { $n ->
        [one] chunk goes
       *[other] chunks go
    } of { $all }
world_trim-plan-size = The world's land gets smaller by { $size }
world_trim-plan-backup = The old files go to the backup first, so the trim can be undone.
world_trim-plan-unreadable = Chunks that could not be read: { $n }. They are left alone.
world_trim-warn = { $n ->
        [one] A place you marked by hand has something important
       *[other] Places you marked by hand have something important
    }
world_trim-warn-time = Players were there up to { $time }
world_trim-warn-mark = Near: { $what }
world_trim-warn-near = Something worth keeping is near
world_trim-warn-finds = There is: { $what }
world_trim-spare = Keep important places
    .tip = Take the “{ world_trim-tool-cut }” mark off the places with something important. They will stay.
world_trim-show = Show
    .tip = Show these places on the map
world_trim-spared = { $n ->
        [one] { $n } chunk with something important stays
       *[other] { $n } chunks with something important stay
    }
world_trim-shown = Places with something important: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-trimming = Trimming: { $done } of { $all }
world_trim-go = Trim…
    .reading = The world has to be read to the end first
    .none = Nothing to remove: move the slider or mark places by hand
    .game = Close the game first
    .elsewhere = This world is in another game's folder. Pick that game in Modivi, then it can be trimmed
world_trim-game-open = The game is open: close it and try again.
world_trim-done = { $n } { $n ->
        [one] chunk removed
       *[other] chunks removed
    }, the world's land got smaller by { $size }
world_trim-skipped = Files left as they were: { $n }.
world_trim-stopped = The game is open. Trimming stopped and the remaining files are unchanged.

## The question before trimming
world_trim-ask = Trim “{ $name }”?
world_trim-ask-what = { $n } { $n ->
        [one] chunk goes
       *[other] chunks go
    } in “{ $place }”. The world's land gets smaller by { $size }.
world_trim-ask-all = All dimensions will be trimmed. Protected places stay in every dimension. Manual removals apply only here.
world_trim-ask-again = When someone comes to these places again, the game makes them anew, as they were before any player came: without buildings or traces.
world_trim-ask-backup = The old files go to the backup. The disk space is freed when you delete that backup in “{ history-title }” or in “{ space-title }”.
world_trim-ask-undo = You can undo it in “{ history-title }”. Better before playing this world again: undoing puts these parts of the world back whole, as they are now.
world_trim-ask-go = Trim
world_trim-ask-wait = Wait a few seconds and look once more at what goes

world_trim-close = Stop trimming and close Modivi after the current region? You can undo completed changes in “{ history-title }”.
world_trim-discard = Close and lose manual trim marks in every dimension?
world_trim-finishing = Finishing the current region…
world_trim-cancelled = Trimming stopped. The remaining regions are unchanged.
world_trim-busy = Wait for the queued changes to finish.
