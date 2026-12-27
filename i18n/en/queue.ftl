queue-more = Details
queue-go-on = Resume
    .tip = I'll do what's left and pick up the started downloads where they stopped.
queue-pause-tip = I'll stop the work: what's downloaded is kept, and you can resume at any time — downloads pick up where they stopped.
queue-line-reading = Checking the game…
queue-line-pack = Looking at what's in the modpack…
queue-line-getting = Downloading { $first } · { $mb }
queue-line-getting-two = Downloading { $first } and { $second } · { $mb }
queue-line-getting-more = Downloading { $first } and { $n } more · { $mb }
queue-line-mb = { $got } of { $size }
queue-line-parts = in parts
    .tip = “{ setup-parts }” is on: downloads stalled here, so files come in small parts. It's slower, but they get through. You can turn it off in “{ setup-title }”.
queue-line-doing = { $task }…
queue-line-checking = Checking how it went…
queue-line-pausing = Pausing…
queue-line-paused = Paused: { $task }
queue-line-paused-mb = Paused: { $task } · { $mb }
queue-line-game = Close the game and I'll finish: { $task }
# The Minecraft launcher is open: a new game goes into its list once it is closed. $task: what waits.
queue-line-launcher = Close the Minecraft Launcher and I'll finish: { $task }
queue-line-offline = The internet connection dropped. I'll resume when it's back
queue-line-more = { $n } more in the queue
queue-line-play = then I'll open the game
queue-line-done = Done: { $task }
queue-line-failed = Didn't work: { $n } of { $total }
queue-line-decide = { $n ->
    [1] One task is waiting for your decision
   *[other] Waiting for your decision: { $n }
}
queue-title = Progress
queue-decide = Needs your decision
queue-now = Now: { $task }
queue-now-paused = Paused: { $task }
queue-cancel-rest = Cancel the rest
    .tip = What's already installed stays; I won't do the rest. You can undo it in “{ history-title }”.
queue-next = Next
queue-done = Done
queue-remove = Remove from queue
queue-button-named = { $button }: “{ $task }”
queue-parts = Download in parts
queue-pace-finding = Finding the right size of parts for this network.
queue-pace-small = This network breaks off long downloads, so files come in small parts. It is slower, but they get here.
queue-pace-few = The network slows down when many parts come at once, so fewer come together. It is slower, but they get here.
queue-pace-usual = The network works as usual: the parts are big, the speed is normal.
queue-undo = Undo
queue-space = Disk space
queue-stopped = stopped
queue-stopped-left = stopped, { $n } { $n ->
        [one] change
       *[other] changes
    } left
queue-in-game = in “{ $game }”
queue-files-wait = and { $n } more { $n ->
    [one] file waiting
   *[other] files waiting
}
queue-steps = Done: { $done } of { $total }
queue-old-stay = Until the new versions arrive, the old ones stay: the game works as before.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Install anyway
    .tip = The new files go in although they bring this problem. All of it can be undone later.
queue-hint = You can install more: new things join the queue. Everything can be undone in “{ history-title }”.
queue-paused-hint = Nothing is lost while paused: what's downloaded stays, and “{ queue-go-on }” picks up where it stopped. You can play meanwhile: the old versions are in place.
queue-in-queue = In the queue
queue-getting-pct = Downloading, { $pct }%
queue-went = Done
queue-not-got = Didn't work
queue-close = Not everything is installed yet
queue-close-state = Done: { $done } of { $total }{ $more ->
    [0] .
   *[other] , and { $more } more in the queue.
}
queue-close-note = If you close now, what's done stays. Modivi will offer to install the rest when you open it again.
# In place of queue-close-note, or under it, while a game put beside another one is not copied yet.
queue-close-beside = The new game isn't copied yet. If you close now, it won't appear: you'll have to install it alongside again later. The old game won't change.
queue-close-new = The new installation isn't in the launcher yet. If you close now, it won't appear: you'll have to install the modpack again.
queue-close-wait = Wait
queue-close-now = Close now
queue-left = Last time not everything got installed
queue-left-note = { $n } { $n ->
    [one] change is
   *[other] changes are
} left. You can install the rest now.
queue-left-go = Install the rest
queue-left-no = No thanks
queue-left-unmade = There's no installation “{ $name }” yet: last time Modivi was closed before making it.
queue-left-make = Install
queue-task-in = { $task } (for “{ $game }”)
queue-line-in = { $what } (for “{ $game }”)
queue-line-stopped = Stopped: { $task }
queue-line-server = Stop the server and I'll finish: { $task }

queue-journal-error = Changes were made, but the usual journal could not be saved. Check the backup in “{ history-title }”.

queue-line-copying = Copying the world “{ $world }” · { $mb }
queue-line-copying-first = { $task }: copying “{ $world }” · { $mb }
queue-line-putting = Putting the world “{ $world }” back · { $mb }
queue-copies-first = I'll start changing the loader and the mods only once all the copies are ready and checked.
queue-pause-copies = Finished copies are kept; the unfinished one will start over.
# The same two for a game put beside another one: its worlds, mods and settings are copied from there.
queue-copies-beside = The old game doesn't change: I only take copies from it.
queue-pause-beside = What is copied so far won't be kept: I'll start copying over later.
