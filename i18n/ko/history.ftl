history-title = Modivi가 바꾼 것
history-hint = 모든 변경은 되돌릴 수 있어요. 예전 파일은 사본으로 남아 있어요.
history-reading = 바뀐 것을 읽는 중…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = 아직 되돌릴 수 있는 변경이 없어요.

history-total = 사본 용량: { $size }

history-free = 공간 비우기…
    .tip = ‘디스크 공간’이 열려요. 한 달보다 오래된 사본을 한꺼번에 지울 수 있어요.
history-folder = 사본 폴더 열기


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = { $when } 기록과 같은 파일이 있어요. 디스크에는 한 번만 저장돼요

history-what-exactly = 자세히: 파일 { $n }개
history-old = 오래된 기록이에요. 뺀 파일은 돌아오지만 새 버전은 그대로 남아요. 남는 것은 나중에 ‘내 게임’ 페이지가 알려 줘요
history-ai = AI가 했어요
history-undo = 원래대로 되돌리기

history-delete-tip = 사본을 완전히 지워요. 그러면 이 변경은 더 이상 되돌릴 수 없어요.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = 사본 완전히 지우기: { $what }


history-step-on = 켰어요: { $file }
history-step-off = 껐어요: { $file }
history-step-replaced = 바꿨어요: { $file }

history-step-swapped = { $old } 대신 { $new }
history-step-removed = 뺐어요: { $file }
history-step-added = 추가했어요: { $file }



history-files = { $act ->
        [updated] 업데이트
        [added] 설치
        [removed] 뺌
        [off] 끔
        [on] 켬
       *[changed] 변경
    }: { $what }

history-trim = 세계 ‘{ $world }’ 다듬기

history-settings = 모드 설정 변경: 파일 { $n }개
history-options = 게임 설정 변경
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = 변경: { $what }
history-launcher = 런처의 설치 설정 변경

history-world = { $act ->
        [added] 세계 ‘{ $name }’ 추가
        [removed] 세계 ‘{ $name }’ 뺌
       *[changed] 세계 ‘{ $name }’을(를) 사본으로 되돌림
    }

history-mixed = 파일 { $n }개 변경: { $parts }

history-undone = 원래대로 되돌림: { $what }



history-what-files = { $kind ->
        [mod] 모드 { $n }개
        [pack] 리소스 팩 { $n }개
        [shader] 셰이더 { $n }개
        [plugin] 플러그인 { $n }개
       *[datapack] 데이터 팩 { $n }개
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] 모드 { $n }개
        [pack] 리소스 팩 { $n }개
        [shader] 셰이더 { $n }개
        [plugin] 플러그인 { $n }개
       *[datapack] 데이터 팩 { $n }개
    } — { $names }

history-what-file = { $kind ->
        [mod] 모드
        [pack] 리소스 팩
        [shader] 셰이더
        [plugin] 플러그인
       *[datapack] 데이터 팩
    } ‘{ $name }’

history-what-settings = 모드 설정 (파일 { $n }개)
history-what-options = 게임 설정
history-what-launcher = 런처의 설치 설정

history-what-world = 세계 ‘{ $name }’

history-what-mixed = 파일 { $n }개 ({ $parts })

history-part-mods = 모드
history-part-packs = 리소스 팩
history-part-shaders = 셰이더
history-part-datapacks = 데이터 팩
history-part-plugins = 플러그인
history-part-worlds = 세계
history-part-settings = 모드 설정
history-part-options = 게임 설정
history-part-launcher = 런처
history-part-other = 다른 파일



history-undo-what = { $what } — { $ago }
history-undo-note = 이 변경 뒤에 생긴 파일도 지워지지 않아요. 그것도 사본에 들어가고, 나중에 되돌릴 수 있어요.



history-delete-ask = 사본을 완전히 지울까요? ({ $size })
    .text = 모드와 세계, 설정 자체는 바뀌지 않아요. 하지만 이 변경은 더 이상 되돌릴 수 없어요.
history-delete-shared = 사본을 완전히 지울까요? ({ $size } 확보)
    .text = 파일 일부는 { $when } 기록에도 있어요. 그쪽에는 남아 있어서 그 기록은 계속 되돌릴 수 있어요. 모드와 세계, 설정 자체는 바뀌지 않아요. 하지만 이 변경은 더 이상 되돌릴 수 없어요.
history-delete-go = { common-delete-forever }

history-unfinished = 끝나지 않음: 변경 도중에 Modivi가 닫혔어요. ‘{ history-undo }’를 누르면 이미 들어간 것도 빠져요.

history-bulk-hint = — 체크하면 여러 개를 한꺼번에 되돌리거나 사본을 지울 수 있어요

history-bulk-undo = 원래대로 되돌리기 ({ $n })
    .tip = 체크한 변경을 최신 것부터 하나씩 되돌려요

history-bulk-delete = 사본 지우기 ({ $n })
    .tip = 체크한 변경의 사본을 완전히 지워요. 그러면 이 변경들은 더 이상 되돌릴 수 없어요.

history-undo-many = 변경 { $n }개를 원래대로 되돌릴까요?
    .note = 최신 것부터 하나씩 되돌려요. 하나라도 끝까지 되돌리지 못하면, 파일이 섞이지 않도록 나머지는 건드리지 않아요. 이 변경들 뒤에 생긴 파일도 지워지지 않아요. 그것도 사본에 들어가요.

history-undo-task = 원래대로 되돌리기: { $what }

history-delete-many = 변경 { $n }개의 사본을 완전히 지울까요? ({ $size } 비워짐)
    .text = 모드, 세계, 설정 자체는 바뀌지 않아요. 하지만 이 변경들은 더 이상 되돌릴 수 없어요.
    .shared = 파일 일부는 다른 기록에도 있어요. 거기에는 남아 있으니 그 기록은 되돌릴 수 있어요. 모드, 세계, 설정 자체는 바뀌지 않지만, 이 변경들은 더 이상 되돌릴 수 없어요.

history-newer-change = 나중에 다시 바뀐 파일이 있어요. 이전 사본만 복원하면 게임에 두 버전이 남을 수 있어요.

history-instance-limit = Modrinth App에서 인스턴스 항목이 사라져요. 다시 되돌리면 파일만 복원돼요.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } { $from }에서 { $to }(으)로
# The game's memory in GB, before and after.
history-said-memory = 게임 메모리 { $from }GB에서 { $to }GB로
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = { $names } 설정
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = { $name } 설정 — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = 게임 설정 — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = 시뮬레이션 거리
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = 이전 버전으로 되돌림: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = 이유: { $why }
