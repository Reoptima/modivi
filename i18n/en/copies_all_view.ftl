# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Show copies
copies_all_view-hide = Collapse
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Copies of worlds take { $size } more.
copies_all_view-about = A world can be put back from a copy if something happens to it. Tick the copies you don't need any more.
copies_all_view-none = There are no copies of worlds yet. You can make one in a world's window, on the “{ world-tab-copies }” tab.
copies_all_view-extra = Select all but the newest
copies_all_view-delete = Delete selected
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } copy
       *[other] { $n } copies
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = All copies of the world “{ $world }”
copies_all_view-tick-copy = Copy of the world “{ $world }”: { $when }
copies_all_view-folder-name = Show the file of a copy of “{ $world }”: { $when }
copies_all_view-back-name = Put the world “{ $world }” back from the copy: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = game
# Marks of a copy.
copies_all_view-newest = newest
copies_all_view-only = the only one
copies_all_view-before = before the switch to { $mc }
    .tip = I made this copy before the game switched to { $mc }. With it, the switch can be undone together with the world.
copies_all_view-broken = damaged
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Full copy and { $n ->
        [one] { $n } addition
       *[other] { $n } additions
    } to it
copies_all_view-grows = The mod adds new copies to this one, so it can only be deleted together with all of this mod's older copies.
copies_all_view-sealed = The mod adds new copies to this one, and beside it is a copy of this mod that Modivi can't read. So this one can't be deleted.
copies_all_view-gone = These worlds aren't in the game any more
copies_all_view-gone-text = The copies are all that is left of them.
# $size: "3,1 ГБ".
copies_all_view-rest = Another { $size } in these folders are not copies of worlds, or copies Modivi can't read. It leaves them alone.

## The question before copies are deleted for good
copies_all_view-ask = Delete { $n ->
        [one] { $n } copy
       *[other] { $n } copies
    } of worlds for good — { $size }?
copies_all_view-ask-one = Delete the copy of “{ $world }” for good — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Delete the last copy of “{ $world }” for good?
       *[other] Delete all copies of “{ $world }” for good?
    }
copies_all_view-ask-text = { $n ->
        [1] The world itself won't change. But a deleted copy can't be brought back: it won't be in “{ history-title }”.
       *[other] The worlds themselves won't change. But deleted copies can't be brought back: they won't be in “{ history-title }”.
    }
copies_all_view-ask-only = There are no other copies of this world. If something happens to it, there will be nothing to put it back from.
copies_all_view-ask-gone = This world isn't in the game any more
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] The copy from { $when } ({ $size }) is all that is left of it. Once it's deleted, there is nothing to put the world back from.
       *[other] These copies ({ $size }) are all that is left of it. Once they're deleted, there is nothing to put the world back from.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] The world { $names } isn't in the game any more. Without its copies there will be nothing to put it back from.
       *[other] The worlds { $names } aren't in the game any more. Without their copies there will be nothing to put them back from.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = The copy of “{ $world }” ({ $when }) was made before the switch to { $mc }. Without it the game itself can still be brought back, but not this world.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 will go on showing the deleted copies in its list in the game, but you won't be able to go back to them.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } copy
       *[other] { $n } copies
    }
copies_all_view-ask-newest = The newest one stays: { $days ->
        [0] today, { $time }.
        [1] yesterday, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = The newest of those left: { $days ->
        [0] today, { $time }.
        [1] yesterday, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = No copies of this world will be left.
