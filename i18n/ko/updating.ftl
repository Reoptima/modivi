## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = 업데이트할 수 있어요
# While it is not checked which of them go in.
updating-list = 업데이트
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = 함께 필요한 모드
updating-held = 충돌 때문에 업데이트할 수 없어요
updating-stuck = { $what ->
        [new] 지금은 설치할 수 없어요
       *[old] 지금은 업데이트할 수 없어요
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = { $ago } 나옴
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from }에서 { $to }(으)로
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = 함께: { $names }
updating-refuses = ‘{ $name }’ { $version } 버전과 함께 쓸 수 없어요
updating-refused = ‘{ $name }’ { $version } 버전이 이 버전과 맞지 않아요
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] “{ $name }” { $version }이(가) 이 버전에 없는 부분을 사용합니다
       *[0] “{ $name }” { $version }이(가) 이 버전에 없는 부분을 사용하므로 제대로 작동하지 않을 수 있습니다
    }
updating-needs = { $what ->
        [new] ‘{ $name }’ 모드가 필요한데 지금은 설치할 수 없어요
       *[old] ‘{ $name }’의 새 버전이 필요해요
    }
# Under a new mod that is here already.
updating-twice = 이미 설치됨: ‘{ $name }’ { $version }
updating-unread = 확인 안 됨: 파일을 읽지 못했어요
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = 일부만 확인함: 파일의 일부를 미리 읽지 못했어요
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = 일부만 확인함: 필요한 ‘{ $name }’을(를) 끝까지 읽지 못했어요
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] 리소스 팩
        [shader] 셰이더
       *[datapack] 데이터 팩
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = 새 모드, 필요한 곳: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = { $name } { $version } 설치
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = 이 모드는 아직 없어요. 설명을 불러오지 못했어요.
# Over it: a mod that is not here yet.
updating-about = 어떤 모드인지: { $name }
# The title when not one can be updated.
updating-none = 지금은 업데이트할 수 없어요
updating-checking = { $what ->
        [new] 다른 모드와 함께 쓸 수 있는지 확인하는 중…
       *[old] 무엇을 함께 업데이트할 수 있는지 확인하는 중…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] 다른 모드와 함께 쓸 수 있는지 확인하지 못했어요: { $error }
       *[old] 무엇을 업데이트할 수 있는지 확인하지 못했어요: { $error }
    }
updating-fine = { $what ->
        [new] 확인했어요. 모드들이 직접 적은 내용으로는 고장 나는 게 없어요.
       *[old] 확인했어요. 모드들이 직접 적은 내용으로는 업데이트해도 고장 나는 게 없어요.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] 체크한 것을 모두 설치하면 게임이 실행되지 않아요. 모드에 직접 그렇게 적혀 있어요.
       *[old] 체크한 것을 모두 업데이트하면 게임이 실행되지 않아요. 모드에 직접 그렇게 적혀 있어요.
    }
# $errors: what went wrong, several joined.
updating-not-read = 읽지 못한 파일이 있어요: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = 파일을 내려받으면 전체를 확인할게요. 문제가 있으면 아무것도 바꾸지 않고 알려 줄게요.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = 이것도 필요해요: { $names }. 없으면 고른 것을 업데이트할 수 없어서 미리 체크해 두었어요.
updating-said-on = { $what ->
        [new] 이것도 체크했어요: { $names }. ‘{ $name }’ 모드는 함께 해야만 설치할 수 있어요.
       *[old] 이것도 체크했어요: { $names }. ‘{ $name }’ 모드는 함께 해야만 업데이트할 수 있어요.
    }
updating-said-off = 이것도 체크를 해제했어요: { $names }. ‘{ $name }’의 새 버전 없이는 업데이트할 수 없어요.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = 이것도 체크했어요: { $names }. ‘{ $name }’은(는) 이것과 함께일 때만 필요해요.
updating-said-without = { $what ->
        [new] ‘{ $name }’에 체크하지 않으면 설치할 수 없어요: { $names }. 여기 체크도 해제했어요.
       *[old] ‘{ $name }’ 없이는 업데이트할 수 없어요: { $names }. 여기 체크도 해제했어요.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = 이것도 체크를 해제했어요: { $names }. 나머지가 없으면 필요 없어요.
# The card on the right. $n: how many updates.
updating-card = 충돌 때문에 지금 업데이트할 수 없어요: { $n }개
    .text = 이 모드들의 새 버전은 지금 설치된 것과 함께 쓸 수 없어요. 하나라도 업데이트하면 게임이 실행되지 않아요. 충돌이 없는 버전이 나오면 다시 알려 줄게요.
# Over the mods in the way. $n: how many.
updating-blockers = 충돌하는 모드:
# Under such a mod. $n: how many updates.
updating-holds = 막고 있는 업데이트: { $n }개
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] 설명에 따르면 맞는 알파 버전 { $version }이(가) 있습니다.
       *[beta] 설명에 따르면 맞는 베타 버전 { $version }이(가) 있습니다.
    } 이런 버전은 “{ setup-title }” → “{ setup-channel-title }”에서 선택하면 제안합니다.
updating-blocker-needed = 다른 모드에 필요해서 끌 수 없어요
updating-blocker-both = { $what ->
        [new] 방해하는 모드가 또 있어요
       *[old] 이 업데이트를 막는 모드가 또 있어요
    }
# The button beside it.
updating-off = 끄고 { $n }개 업데이트
# Under it once that was pressed, and the way back.
updating-goes-off = 꺼질 거예요
updating-keep = 끄지 않기
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = 지금 업데이트할 수 없어요: { $n }개
# On the right until one is picked.
updating-pick = { $what ->
        [new] 왼쪽에서 모드를 누르면 어떤 모드인지, 무엇이 새로운지 여기에 나와요.
       *[old] 왼쪽에서 이름을 누르면 새로운 점이 여기에 나와요.
    }
# At the bottom, beside the buttons.
updating-back = ‘{ history-title }’에서 모두 되돌릴 수 있어요
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = 새 모드
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = 함께 업데이트돼요
# Under one of them, small. $names: the mods that need it.
updating-wanted = 새 버전이 필요한 곳: { $names }
