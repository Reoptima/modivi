## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = 업데이트할 수 있어요
# While it is not checked which of them go in.
updating-list = 업데이트
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = 함께 필요한 모드
updating-held = 충돌 때문에 업데이트할 수 없어요
updating-stuck = 지금은 업데이트할 수 없어요
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [나온 지 하루가 안 돼서](term-fresh) 체크하지 않았어요
    .ticked = [나온 지 하루가 안 됐어요](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n }개는 체크 안 함: [나온 지 하루가 안 됐어요](term-fresh)
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [{ $ago } 나옴](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from }에서 { $to }(으)로
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = 함께: { $names }
updating-refuses = ‘{ $name }’ { $version } 버전과 함께 쓸 수 없어요
updating-refused = ‘{ $name }’ { $version } 버전이 이 버전과 맞지 않아요
updating-needs = ‘{ $name }’의 새 버전이 필요해요
updating-unread = 확인 안 됨: 새 버전을 읽지 못했어요
# The title when not one can be updated.
updating-none = 지금은 업데이트할 수 없어요
updating-checking = 무엇을 함께 업데이트할 수 있는지 확인하는 중…
# $error: what went wrong.
updating-failed = 무엇을 업데이트할 수 있는지 확인하지 못했어요: { $error }
updating-fine = 확인했어요. 모드들이 직접 적은 내용으로는 업데이트해도 고장 나는 게 없어요.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = 체크한 것을 모두 업데이트하면 게임이 실행되지 않아요. 모드에 직접 그렇게 적혀 있어요.
# $errors: what went wrong, several joined.
updating-not-read = 새 버전 중 읽지 못한 것이 있어요: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = 이것도 필요해요: { $names }. 없으면 고른 것을 업데이트할 수 없어서 미리 체크해 두었어요.
updating-said-on = 이것도 체크했어요: { $names }. ‘{ $name }’ 모드는 함께 해야만 업데이트할 수 있어요.
updating-said-off = 이것도 체크를 해제했어요: { $names }. ‘{ $name }’의 새 버전 없이는 업데이트할 수 없어요.
# The card on the right. $n: how many updates.
updating-card = 충돌 때문에 지금 업데이트할 수 없어요: { $n }개
    .text = 이 모드들의 새 버전은 지금 설치된 것과 함께 쓸 수 없어요. 하나라도 업데이트하면 게임이 실행되지 않아요. 충돌이 없는 버전이 나오면 다시 알려 줄게요.
# Over the mods in the way. $n: how many.
updating-blockers = 충돌하는 모드:
# Under such a mod. $n: how many updates.
updating-holds = 막고 있는 업데이트: { $n }개
updating-blocker-needed = 다른 모드에 필요해서 끌 수 없어요
updating-blocker-both = 이 업데이트를 막는 모드가 또 있어요
# The button beside it.
updating-off = 끄고 { $n }개 업데이트
# Under it once that was pressed, and the way back.
updating-goes-off = 꺼질 거예요
updating-keep = 끄지 않기
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = 지금 업데이트할 수 없어요: { $n }개
# On the right until a mod is picked.
updating-pick = 왼쪽에서 모드를 누르면 새로운 점이 여기에 나와요.
# At the bottom, beside the buttons.
updating-back = ‘{ history-title }’에서 모두 되돌릴 수 있어요
