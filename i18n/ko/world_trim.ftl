# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = 다듬으면 사라져요
world_trim-here-picked = 사라져요: 직접 표시했어요
world_trim-here-important = 사라져요: 직접 표시했지만 여기에 중요한 것이 있어요
world_trim-here-pinned = 남아요: 직접 고정했어요
world_trim-here-guarded = 남아요: 가까이에 중요한 것이 있어요
world_trim-here-stays = { $n ->
        [0] 남아요: 시간으로는 아무것도 없애지 않아요
       *[other] 남아요: 플레이어가 여기에 { $n }분보다 오래 있었어요
    }
world_trim-here-recent = 남아요: 최근에 누가 왔어요
world_trim-here-played = 남아요: 플레이한 곳에서 청크 { $n }개 안이에요
world_trim-here-finished = 남아요: 게임이 이곳을 다 만들었어요
world_trim-here-unreadable = 남아요: 읽을 수 없었어요

## The ways to trim
world_trim-ways = 다듬는 방법
world_trim-way-gentle = 조심스럽게
    .text = 게임이 만들다 만 세계의 가장자리만 없애요.
world_trim-way-usual = 보통
    .text = 플레이어가 { $minutes }분보다 짧게 있었고, 플레이한 곳에서 청크 { $margin }개보다 먼 곳이에요. 중요한 것 주변 청크 { $radius }개는 건드리지 않아요.
world_trim-way-strong = 강하게
    .text = 플레이어가 { $minutes }분보다 짧게 있었던 곳이에요. 중요한 것 주변 청크 { $radius }개는 건드리지 않아요.
world_trim-way-stronger = 아주 강하게
    .text = 플레이어가 { $minutes }분보다 짧게 있었던 곳이에요. 중요한 것 주변 청크 { $radius }개는 건드리지 않아요.
world_trim-way-own = 직접 설정
    .text = ‘{ world_trim-tune }’에서 정한 대로예요.
world_trim-tune = 조정하기
world_trim-tune-edges = ‘{ world_trim-way-gentle }’에서는 시간과 마지막 방문을 세지 않아요. 덜 만든 가장자리만 사라져요.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = 규칙이 뭐라 해도 이 청크는 남아요
world_trim-card-cut = { world_trim-tool-cut }
    .tip = 규칙이 남겨도 이 청크는 사라져요
world_trim-card-rules = 규칙대로
    .tip = 사라질지 남을지 위의 규칙대로 정해져요

## Trimming
world_trim-title = 땅 다듬기
    .text = 플레이어가 거의 가지 않은 곳을 세계에서 없애서 세계를 작게 만들어요. 나중에 그곳에 가면 게임이 그곳을 플레이어가 오기 전 모습으로 다시 만들어요.
world_trim-time = { $n ->
        [0] 시간으로는 아무것도 없애지 않기
       *[other] 플레이어가 { $n }분보다 짧게 있었던 곳 없애기
    }
world_trim-radius = 플레이어, 침대, 표시, 소중한 것 주변은 건드리지 않기: 청크 { $n }개 (블록 { $blocks }개)
    .tip = 청크는 16 × 16 블록 크기의 세계 조각이에요. 상자와 통은 자기 청크만 지켜요.
world_trim-margin = { $n ->
        [0] 플레이한 곳 주변에 여유를 남기지 않기
       *[other] 플레이한 곳 주변 청크 { $n }개 남기기
    }
    .tip = 플레이어가 위의 시간 이상 있었던 곳이에요. 그 주변 땅은 거기서 보이고, 게임과 모드가 어차피 플레이어 주변에 만들어요. 덜 만든 가장자리는 여기서도 사라져요.
world_trim-margin-from = { $who ->
        [mod] { $name }이(가) 플레이어 주변 청크 { $far }개까지 땅을 만들어요.
        [lan] { $name }이(가) 플레이어 주변 청크 { $far }개까지 땅을 만들어요. 세계를 ‘LAN 서버 열기’로 열었거나 서버에서 돌아갈 때요.
       *[game] 게임이 플레이어 주변 청크 { $far }개까지 땅을 만들어요. 설정의 ‘렌더 거리’ 값이에요.
    }
world_trim-opened = 열어 본 상자 남기기
    .tip = 상자만 열어 보고 떠난 곳이에요. 체크를 끄면 이런 곳도 사라질 수 있고, 그곳에는 다시 닫힌 상자가 생겨요.
world_trim-age = { $n ->
        [0] 마지막으로 언제 왔는지는 상관없음
        [7] 그리고 일주일 동안 아무도 오지 않은 곳
        [30] 그리고 한 달 동안 아무도 오지 않은 곳
        [90] 그리고 석 달 동안 아무도 오지 않은 곳
        [180] 그리고 반년 동안 아무도 오지 않은 곳
        [365] 그리고 1년 동안 아무도 오지 않은 곳
       *[other] 그리고 { $n }일 동안 아무도 오지 않은 곳
    }
    .tip = 최근에 누가 왔던 곳은 거기서 보낸 시간이 짧아도 남겨요.
world_trim-all = 모든 차원에서
    .tip = { world_trim-ask-all }
world_trim-hand = 직접 표시하기
    .text = ‘{ world_trim-tool-keep }’나 ‘{ world_trim-tool-cut }’를 고르고 지도 위에서 마우스를 움직이세요. 또는 청크를 클릭하고 그 카드에서 정하세요.
world_trim-tool-look = 보기
world_trim-tool-keep = 남기기
world_trim-tool-cut = 없애기
world_trim-tool-erase = 표시 지우기
world_trim-brush = 붓:
world_trim-brush-frame = 사각형
    .tip = 드래그하거나 두 모서리를 클릭하세요. 키보드에서는 각 모서리에서 Enter를 누르세요. 방향키로 중심을 한 청크씩 옮기고 Esc로 첫 모서리를 취소할 수 있어요.
world_trim-hand-count = 고정: { $keep }, 직접 없애기: { $cut }
world_trim-hand-clear = 표시 초기화
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = 실행 취소
    .tip = 실행 취소: { $step }
    .none = 되돌릴 게 없어요.
world_trim-redo = 다시 실행
    .tip = 다시 실행: { $step }
    .none = 다시 할 게 없어요.
    .keys = { $redo } 또는 { $also }
world_trim-undone = 취소했어요: { $step }
world_trim-redone = 다시 했어요: { $step }
world_trim-undo-trimmed = 다듬기는 이미 세계에 기록됐어요. ‘{ history-title }’에서 되돌릴 수 있어요.
# A step; $n: the chunks it changed.
world_trim-step-keep = 청크 { $n }개 ‘{ world_trim-tool-keep }’
world_trim-step-cut = 청크 { $n }개 ‘{ world_trim-tool-cut }’
world_trim-step-erase = 청크 { $n }개 ‘{ world_trim-tool-erase }’
world_trim-step-rules = 청크 { $n }개 ‘{ world_trim-card-rules }’
world_trim-step-clear = ‘{ world_trim-hand-clear }’
world_trim-step-spare = 청크 { $n }개 ‘{ world_trim-spare }’
# $way: the way's name (world_trim-way-*).
world_trim-step-way = ‘{ $way }’
world_trim-step-tune = ‘{ world_trim-tune }’ 변경
world_trim-key-stays = 남음
world_trim-key-goes = 사라짐
world_trim-key-guarded = 남음: 가까이에 중요한 것
world_trim-key-pinned = 직접 고정
world_trim-key-picked = 직접 없애기
world_trim-key-important = 직접 없애기, 하지만 중요한 것이 있음
world_trim-plan-chunks = 청크 { $all }개 중 { $n }개가 사라져요
world_trim-plan-size = 세계의 땅이 { $size } 작아져요
world_trim-plan-backup = 예전 파일은 먼저 백업으로 가서 다듬기를 되돌릴 수 있어요.
world_trim-plan-unreadable = 읽지 못한 청크: { $n }개. 건드리지 않아요.
world_trim-warn = 직접 표시한 곳에 중요한 것이 있어요
world_trim-warn-time = 플레이어가 그곳에 최대 { $time } 있었어요
world_trim-warn-mark = 가까이에: { $what }
world_trim-warn-near = 가까이에 소중한 것이 있어요
world_trim-warn-finds = 그곳에 있는 것: { $what }
world_trim-spare = 중요한 곳은 남기기
    .tip = 중요한 것이 있는 곳에서 ‘{ world_trim-tool-cut }’ 표시를 지워요. 그곳은 남아요.
world_trim-show = 보기
    .tip = 이 곳들을 지도에서 보기
world_trim-spared = 중요한 것이 있는 청크 { $n }개가 남아요
world_trim-shown = 중요한 것이 있는 곳: 청크 { $n }개
world_trim-trimming = 다듬는 중: { $all }개 중 { $done }개
world_trim-go = 다듬기…
    .reading = 먼저 세계를 끝까지 읽어야 해요
    .none = 없앨 것이 없어요: 슬라이더를 움직이거나 없앨 곳을 직접 표시하세요
    .game = 먼저 게임을 닫으세요
    .elsewhere = 이 세계는 다른 게임 폴더에 있어요. Modivi에서 그 게임을 고르면 다듬을 수 있어요
world_trim-game-open = 게임이 열려 있어요. 닫고 다시 해 보세요.
world_trim-done = 청크 { $n }개를 없앴고 세계의 땅이 { $size } 작아졌어요
world_trim-skipped = 그대로 둔 파일: { $n }개.
world_trim-stopped = 게임이 열려 있어 다듬기를 멈췄어요. 남은 파일은 그대로예요.

## The question before trimming
world_trim-ask = ‘{ $name }’을(를) 다듬을까요?
world_trim-ask-what = ‘{ $place }’에서 청크 { $n }개가 사라져요. 세계의 땅은 { $size } 작아져요.
world_trim-ask-all = 모든 차원을 다듬어요. 보호한 청크는 모든 차원에서 남아요. 직접 삭제 표시한 청크는 여기에서만 지워요.
world_trim-ask-again = 누군가 그곳에 다시 오면 게임이 그곳을 플레이어가 오기 전 모습으로 다시 만들어요. 건물이나 흔적은 없어요.
world_trim-ask-backup = 예전 파일은 백업으로 가요. 디스크 공간은 이 백업을 ‘{ history-title }’이나 ‘{ space-title }’에서 지울 때 비어요.
world_trim-ask-undo = ‘{ history-title }’에서 되돌릴 수 있어요. 이 세계에서 다시 플레이하기 전에 하는 게 좋아요. 되돌리면 세계의 이 부분이 지금 모습 그대로 통째로 돌아와요.
world_trim-ask-go = 다듬기
world_trim-ask-wait = 몇 초 기다리고 사라질 것을 한 번 더 보세요

world_trim-close = 지금 지역을 저장한 뒤 다듬기를 멈추고 Modivi를 닫을까요? 변경 사항은 ‘{ history-title }’에서 되돌릴 수 있어요.
world_trim-discard = 닫으면 모든 차원의 다듬기용 수동 표시가 사라져요. 닫을까요?
world_trim-finishing = 현재 지역 저장을 마치는 중…
world_trim-cancelled = 다듬기를 멈췄어요. 나머지 지역은 그대로예요.
world_trim-busy = 대기 중인 변경이 끝날 때까지 기다려 주세요.
