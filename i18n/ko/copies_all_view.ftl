# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = 사본 보기
copies_all_view-hide = 접기
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = 세계 사본이 { $size }를 더 차지하고 있어요.
copies_all_view-about = 세계에 무슨 일이 생기면 사본에서 되돌릴 수 있어요. 더 필요 없는 사본을 체크하세요.
copies_all_view-none = 아직 세계 사본이 없어요. 세계 창의 ‘{ world-tab-copies }’ 탭에서 만들 수 있어요.
copies_all_view-extra = 가장 새로운 것만 빼고 모두 선택
copies_all_view-delete = 선택한 것 지우기
# After a world's name. $size: all of them together.
copies_all_view-head = 사본 { $n }개 · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = 세계 ‘{ $world }’의 모든 사본
copies_all_view-tick-copy = 세계 ‘{ $world }’의 사본: { $when }
copies_all_view-folder-name = 세계 ‘{ $world }’의 사본 파일 보기: { $when }
copies_all_view-back-name = 세계 ‘{ $world }’을(를) 사본으로 되돌리기: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = 게임
# Marks of a copy.
copies_all_view-newest = 가장 새로움
copies_all_view-only = 하나뿐
copies_all_view-before = { $mc } 버전으로 넘어가기 전
    .tip = 게임이 { $mc } 버전으로 넘어가기 전에 만든 사본이에요. 이것이 있으면 세계까지 함께 되돌릴 수 있어요.
copies_all_view-broken = 망가짐
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = 전체 사본과 추가분 { $n }개
copies_all_view-grows = 모드가 새 내용을 이 사본에 덧붙여요. 그래서 이 모드의 이전 사본을 모두 함께 지울 때만 지울 수 있어요.
copies_all_view-sealed = 모드가 새 내용을 이 사본에 덧붙이는데, 옆에 Modivi가 읽지 못하는 이 모드의 사본이 있어요. 그래서 이것은 지울 수 없어요.
copies_all_view-gone = 이 세계들은 이제 게임에 없어요
copies_all_view-gone-text = 남은 것은 사본뿐이에요.
# $size: "3,1 ГБ".
copies_all_view-rest = 이 폴더들의 나머지 { $size }는 세계 사본이 아니거나 Modivi가 읽지 못하는 사본이에요. Modivi는 건드리지 않아요.

## The question before copies are deleted for good
copies_all_view-ask = 세계 사본 { $n }개({ $size })를 완전히 지울까요?
copies_all_view-ask-one = 세계 ‘{ $world }’의 사본({ $size })을 완전히 지울까요?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] 세계 ‘{ $world }’의 마지막 사본을 완전히 지울까요?
       *[other] 세계 ‘{ $world }’의 사본을 모두 완전히 지울까요?
    }
copies_all_view-ask-text = { $n ->
        [1] 세계 자체는 바뀌지 않아요. 하지만 지운 사본은 되돌릴 수 없어요. ‘{ history-title }’에도 남지 않아요.
       *[other] 세계 자체는 바뀌지 않아요. 하지만 지운 사본들은 되돌릴 수 없어요. ‘{ history-title }’에도 남지 않아요.
    }
copies_all_view-ask-only = 이 세계의 다른 사본이 없어요. 세계에 무슨 일이 생기면 되돌릴 것이 없어요.
copies_all_view-ask-gone = 이 세계는 이제 게임에 없어요
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] 남은 것은 { $when } 사본({ $size })뿐이에요. 지우면 세계를 되돌릴 것이 없어요.
       *[other] 남은 것은 이 사본들({ $size })뿐이에요. 지우면 세계를 되돌릴 것이 없어요.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] 세계 { $names }은(는) 이제 게임에 없어요. 사본이 없으면 되돌릴 것이 없어요.
       *[other] 세계 { $names }은(는) 모두 이제 게임에 없어요. 사본이 없으면 되돌릴 것이 없어요.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = 세계 ‘{ $world }’의 사본({ $when })은 { $mc } 버전으로 넘어가기 전에 만든 것이에요. 이것이 없으면 게임은 되돌릴 수 있어도 이 세계는 되돌릴 수 없어요.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3는 게임 안 목록에 지운 사본을 계속 보여 주지만, 그 사본으로 돌아갈 수는 없어요.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: 사본 { $n }개
copies_all_view-ask-newest = 가장 새로운 사본이 남아요: { $days ->
        [0] 오늘 { $time }
        [1] 어제 { $time }
       *[other] { $when }
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = 남는 것 중 가장 새로운 사본: { $days ->
        [0] 오늘 { $time }
        [1] 어제 { $time }
       *[other] { $when }
    }
copies_all_view-ask-nothing = 이 세계의 사본이 하나도 남지 않아요.
