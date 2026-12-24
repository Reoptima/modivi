ui-tag-beta = {" "}(beta)

ui-tag-alpha = {" "}(alpha)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } and { $rest } more
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, updates: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Becomes available in { $n } { $n ->
        [one] second
       *[other] seconds
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Wait { $n } more { $n ->
        [one] second
       *[other] seconds
    }: the button works once the line on it fills up.
ui-waiting = Please wait
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = You can also press Alt + Left arrow, or the back button on the side of your mouse.

ui-failed-start = Couldn't

ui-category-adventure = Adventure

ui-category-cursed = Cursed

ui-category-decoration = Decoration

ui-category-economy = Economy

ui-category-equipment = Equipment

ui-category-food = Food

ui-category-game-mechanics = Game mechanics

ui-category-library = Libraries

ui-category-magic = Magic

ui-category-management = Management

ui-category-minigame = Minigames

ui-category-mobs = Mobs

ui-category-optimization = Optimization

ui-category-social = Social

ui-category-storage = Storage

ui-category-technology = Technology

ui-category-transportation = Transportation

ui-category-utility = Utilities

ui-category-worldgen = World generation

ui-sides-both-optional = in the game; on a server, if you like

ui-sides-both = both in the game and on a server

ui-sides-client = only in the game: a [client-side mod](term-client-mod)

ui-sides-server = only on a server: a [server-side mod](term-server-mod)

ui-sides-client-plain = only in the game

ui-sides-server-plain = only on a server

ui-count-millions = { $whole }.{ $tenth }M

ui-count-thousands = { $n }K
ui-thousands = {","}

ui-size-gb = { $whole }.{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $month ->
        [1] January
        [2] February
        [3] March
        [4] April
        [5] May
        [6] June
        [7] July
        [8] August
        [9] September
        [10] October
        [11] November
        [12] December
       *[other] {""}
    } { $day }

ui-ago-now = just now

ui-ago-minutes = { $n } { $n ->
        [one] minute
       *[other] minutes
    } ago

ui-ago-hours = { $n } { $n ->
        [one] hour
       *[other] hours
    } ago

ui-ago-days = { $n } { $n ->
        [one] day
       *[other] days
    } ago

ui-files = { $n } { $n ->
        [one] file
       *[other] files
    }

ui-size-mb-tenths = { $whole }.{ $tenth } MB
ui-retry = Try again
ui-details = Details
ui-copy = Copy

ui-wait-skip = Don't wait any more
    .tip = The button will work right away, and the question stays. You can turn the wait back on in “{ setup-title }”.
