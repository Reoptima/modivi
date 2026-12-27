# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = there's not enough space on the disk: { $lack } more is needed.
copies-changed = the world was changing while I copied it. Close everything that can change it and try again.
copies-game-open = the game is open right now, and the world may be changing. Close the game and try again.
# Lines of the log. $world: the world's name.
copies-made = The world “{ $world }” is copied
copies-back = The world “{ $world }” is back from a copy
# $n: how many programs in the copy were left out.
copies-back-skipped = The world “{ $world }” is back from a copy. Programs skipped: { $n } — the world doesn't need { $n ->
        [one] it
       *[other] them
    }.
