# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = コピーを見せる
copies_all_view-hide = たたむ
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = ワールドのコピーがほかに { $size } 使っています。
copies_all_view-about = ワールドに何かあっても、コピーからもどせます。もういらないコピーにチェックを入れてください。
copies_all_view-none = ワールドのコピーはまだありません。ワールドのウィンドウの「{ world-tab-copies }」タブで作れます。
copies_all_view-extra = いちばん新しいもの以外をぜんぶ選ぶ
copies_all_view-delete = 選んだものを消す
# After a world's name. $size: all of them together.
copies_all_view-head = コピー { $n } 個 · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = ワールド「{ $world }」のすべてのコピー
copies_all_view-tick-copy = ワールド「{ $world }」のコピー：{ $when }
copies_all_view-folder-name = ワールド「{ $world }」のコピーのファイルを見せる：{ $when }
copies_all_view-back-name = ワールド「{ $world }」をコピーからもどす：{ $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = ゲーム
# Marks of a copy.
copies_all_view-newest = いちばん新しい
copies_all_view-only = これだけ
copies_all_view-before = { $mc } に切りかえる前
    .tip = ゲームを { $mc } に切りかえる前に作ったコピーです。これがあれば、切りかえをワールドごと取り消せます。
copies_all_view-broken = こわれている
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = 全体のコピーと、追加分 { $n } 個
copies_all_view-grows = Modは新しい分をこのコピーに書きたします。そのため、このModの前のコピーとぜんぶいっしょでなければ消せません。
copies_all_view-sealed = Modは新しい分をこのコピーに書きたします。となりに、Modiviが読めないこのModのコピーもあります。そのため、これは消せません。
copies_all_view-gone = これらのワールドはもうゲームにありません
copies_all_view-gone-text = 残っているのはコピーだけです。
# $size: "3,1 ГБ".
copies_all_view-rest = これらのフォルダーのほかの { $size } は、ワールドのコピーではないか、Modiviが読めないコピーです。Modiviは手をつけません。

## The question before copies are deleted for good
copies_all_view-ask = ワールドのコピー { $n } 個（{ $size }）を完全に消しますか？
copies_all_view-ask-one = ワールド「{ $world }」のコピー（{ $size }）を完全に消しますか？
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] ワールド「{ $world }」の最後のコピーを完全に消しますか？
       *[other] ワールド「{ $world }」のコピーをぜんぶ完全に消しますか？
    }
copies_all_view-ask-text = { $n ->
        [1] ワールドそのものは変わりません。でも、消したコピーはもどせません。「{ history-title }」にも入りません。
       *[other] ワールドそのものは変わりません。でも、消したコピーはどれももどせません。「{ history-title }」にも入りません。
    }
copies_all_view-ask-only = このワールドのコピーはほかにありません。何かあっても、もどすもとがなくなります。
copies_all_view-ask-gone = このワールドはもうゲームにありません
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] 残っているのは { $when } のコピー（{ $size }）だけです。消すと、ワールドをもどすもとがなくなります。
       *[other] 残っているのはこれらのコピー（{ $size }）だけです。消すと、ワールドをもどすもとがなくなります。
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] ワールド{ $names }はもうゲームにありません。コピーがないと、もどすもとがなくなります。
       *[other] ワールド{ $names }はどれももうゲームにありません。コピーがないと、もどすもとがなくなります。
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = ワールド「{ $world }」のコピー（{ $when }）は、{ $mc } に切りかえる前に作ったものです。これがないと、ゲームはもどせても、このワールドはもどせません。
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3は、ゲームの中のリストに消したコピーを表示しつづけますが、そこからはもどせません。
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }：コピー { $n } 個
copies_all_view-ask-newest = いちばん新しいコピーが残ります：{ $days ->
        [0] 今日 { $time }
        [1] きのう { $time }
       *[other] { $when }
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = 残る中でいちばん新しいコピー：{ $days ->
        [0] 今日 { $time }
        [1] きのう { $time }
       *[other] { $when }
    }
copies_all_view-ask-nothing = このワールドのコピーは残りません。
