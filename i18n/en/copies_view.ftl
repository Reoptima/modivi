# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = This world is in another game's folder. Pick that game in Modivi, and its copies will show here.

## A copy made now
copies_view-make = Copy the world now
# "backups": the folder's own name, as it is.
copies_view-make-where = A copy is one file in the “backups” folder: the game itself keeps its copies there too.
copies_view-make-game = The game is open. Close it, and the world can be copied.
# $error: why, a small letter first.
copies_view-make-cannot = It can't be copied: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = It takes up to { $need }, the disk has { $free } free.
copies_view-make-need = It takes up to { $need }.
copies_view-make-go = Make a copy
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Not enough space: { $need } is needed, and the disk has { $free } free. Free up { $lack } more.

## While it goes. $got, $all: sizes
copies_view-waits = I'll start once I finish the other tasks
copies_view-paused = Work is paused
copies_view-paused-note = I'll start once you close this window and click “{ queue-go-on }” at the top.
copies_view-starts = Starting…
copies_view-waits-game = Close the game and I'll start
copies_view-copying = Copying the world: { $got } of { $all }
copies_view-copying-note = You can close this window: the copy will finish by itself. Don't open the game yet, or the copying will stop.
copies_view-checking = Checking that the copy is whole
copies_view-putting = Putting the world back: { $got } of { $all }
copies_view-putting-note = You can close this window: the world will come back by itself. Don't open the game yet, or the world will stay as it is now.

## The copies there are
copies_view-reading = Looking for copies…
# A number stands after it.
copies_view-list = Copies of this world
copies_view-none = None yet. Copies made in the game itself will show here too.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Today, { $time }
        [1] Yesterday, { $time }
       *[other] { $when }
    }
copies_view-broken = The file is damaged or wasn't written to the end: the world can't be put back from it
copies_view-folder = Show the copy's file
# For a screen reader: which copy the button is of.
copies_view-folder-name = Show the copy's file: { $when }
copies_view-back = Put back…
copies_view-back-name = Put the world back from the copy: { $when }
copies_view-drop = Delete the copy
copies_view-drop-name = Delete the copy: { $when }
copies_view-note = To delete several copies at once, other worlds' too, use the list of all copies.
    .link = Open the list

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Put the world “{ $world }” back from the copy?
copies_view-ask-now = Now
copies_view-ask-then = After
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Played today at { $time }
        [1] Played yesterday at { $time }
       *[other] Played { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] As it was today at { $time }
        [1] As it was yesterday at { $time }
       *[other] As it was { $when }
    }
copies_view-ask-lost = Everything done in the world after { $when } will be gone from it: new builds, items, explored land.
copies_view-ask-same = The world hasn't changed since: it's the same now as in the copy.
copies_view-ask-backup = The whole present world goes to the backup. If you change your mind, bring it back in “{ history-title }”.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = The world isn't in the game
copies_view-ask-appears = The world will appear in the game's list of worlds again. If you change your mind, undo this in “{ history-title }”.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = The copy is from Minecraft { $mc }, and the game is { $now } now. Open this world in { $mc }: an older version opens it with losses or not at all.
copies_view-ask-older = The copy is from Minecraft { $mc }, and the game is { $now } now. When you open the world, the game converts it for { $now }. The copy itself won't change.
copies_view-ask-stays = The copy stays where it is and can be used again.
copies_view-ask-room = It needs { $need } on the disk, { $free } is free.
copies_view-ask-close = Close the game first.
copies_view-ask-go = Put the world back
