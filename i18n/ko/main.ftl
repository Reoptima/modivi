main-logo-tip = Modivi는 라틴어 modus vivendi, ‘함께 어울려 사는 방법’에서 왔어요. 모드끼리 사이좋게 지내게 해 줘요.

main-help-tip = 사용법: 짧은 안내

main-lang-tip = 창 언어

main-tagline = Minecraft 모드와 세계를 깔끔하게 정리해요

main-game = 게임
    .none = 찾지 못했어요
    .tip = Modivi가 모드를 확인하는 설치 설정이에요. 보통 마지막으로 플레이한 거예요.
    .tip-others = 어떤 설치 설정을 확인할까요: Minecraft 런처의 것 또는 다른 런처의 것.

main-game-instance = { $name } ({ $launcher })

main-play = 플레이
    .open = 게임 실행 중

main-play-running = 게임이 이미 열려 있어요

main-play-lost = { $launcher ->
        [prism] Prism Launcher를
        [modrinth] Modrinth App을
        [curseforge] CurseForge App을
        [atlauncher] ATLauncher를
       *[official] Minecraft 런처를
    } 열게요. 그런데 { $place }에는 아직 들어가지 마세요. 거기서 ‘{ $name }’ 모드로 플레이했는데 지금은 그 모드가 없어서, 그 모드의 것들이 사라져요. 고치는 방법은 ‘내 게임’ 페이지에 있어요.

main-play-errors = { $launcher ->
        [prism] Prism Launcher를
        [modrinth] Modrinth App을
        [curseforge] CurseForge App을
        [atlauncher] ATLauncher를
       *[official] Minecraft 런처를
    } 열게요. 그런데 먼저 ‘내 게임’ 페이지에서 오류 { $n }개를 고쳐 주세요. 게임이 실행되지 않을 수 있어요.

main-play-ready = { $launcher ->
        [prism] Prism Launcher를 열게요. 거기서 ‘{ $game }’ 인스턴스를 실행하세요
        [modrinth] Modrinth App을 열게요. 거기서 ‘{ $game }’ 인스턴스를 실행하세요
        [curseforge] CurseForge App을 열게요. 거기서 ‘{ $game }’ 인스턴스를 실행하세요
        [atlauncher] ATLauncher를 열게요. 거기서 ‘{ $game }’ 인스턴스를 실행하세요
       *[official] Minecraft 런처를 열게요. 거기서 ‘플레이’를 누르세요
    }

main-launcher-opening = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 런처
    } 여는 중…

main-launcher-failed = 안 됐어요: { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 런처
    } 열지 못했어요
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 런처
    }를 이 컴퓨터에서 찾지 못했어요. 직접 열어 주세요.

main-refresh = 다시 확인
    .tip = 파일과 업데이트를 다시 살펴봐요

main-checked = { $n ->
        [0] 아직 확인할 것이 없어요
       *[other] 파일 { $n }개를 { $whole }.{ $tenths }초 만에 확인했어요
    }

main-offline = Modrinth에 연결할 수 없어요. 업데이트는 확인하지 못했어요
main-offline-down = Modrinth가 지금 작동하지 않아요. 업데이트는 확인하지 못했어요
main-offline-closed = Modrinth가 이 네트워크의 접속을 받아 주지 않아요. 업데이트는 확인하지 못했어요
main-offline-busy = Modrinth가 1분만 기다려 달래요. 업데이트는 확인하지 못했어요
main-offline-old = Modrinth가 이 버전의 Modivi에는 더 이상 응답하지 않아요. Modivi를 업데이트하세요
main-offline-clock = 컴퓨터 시계가 맞지 않는 것 같아요. 업데이트는 확인하지 못했어요
main-offline-swapped = 무언가가 Modrinth 연결을 가로채고 있어요(백신, 학교나 회사 네트워크). 업데이트는 확인하지 못했어요
main-offline-remembered = 모드는 마지막으로 Modrinth에 확인했을 때({ $ago })의 정보로 보여 줘요.

main-nav-home = 내 게임

main-nav-build = 내 모드

main-nav-more = 더 보기

main-nav-crashes = 튕김

main-nav-catalog = 새로 찾기

main-running = 지금 게임이 열려 있어요
    .text = 설치하고 업데이트할 수 있어요. 게임을 닫으면 모두 들어가요.

main-loading = 설치된 것을 살펴보는 중…

main-loader = { $loader }을(를) 업데이트할까요? (버전 { $version })
    .ok = 업데이트
    .note = { $name } 설치 프로그램과 똑같이 할게요. 새 버전을 추가하고, 런처에서 내 설치 설정이 그 버전을 쓰게 바꿔요. 모드는 그대로 있어요.
    .note-own = 이 버전의 파일에서 { $name } 부분만 바꾸고, 나머지는 그대로 둘게요. 이 버전을 실행하는 모든 설치 설정에 새 로더가 적용돼요. 모드는 있던 자리에 그대로 남아요.

main-memory = 게임 메모리를 { $gb } GB로 할까요?
    .ok = 정하기
    .note = Minecraft 런처의 내 설치 설정에서 메모리만 바꿀게요. ‘[JVM 인수](term-jvm-args)’의 -Xmx 뒤 숫자예요. 나머지는 그대로예요.

main-close-launcher = 그 전에 Minecraft 런처를 닫아 주세요. 안 그러면 런처가 설정을 덮어쓸 수 있어요. 모든 건 ‘{ history-title }’에서 되돌릴 수 있어요.

main-update-files = { $kind ->
        [mods] 모드 { $n }개를 업데이트할까요?
        [packs] 리소스 팩 { $n }개를 업데이트할까요?
        [shaders] 셰이더 { $n }개를 업데이트할까요?
        [datapacks] 데이터 팩 { $n }개를 업데이트할까요?
       *[files] 파일 { $n }개를 업데이트할까요?
    }
    .ok = 업데이트
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = 교체하기 전에 다운로드한 파일과 활성 모드를 검사해요. 새 충돌이 생기거나 검사를 마치지 못하면 모드를 그대로 둬요.
main-back-files = { $n ->
        [1] 옛 버전으로 돌아갈까요?
       *[other] 파일 { $n }개를 옛 버전으로 돌릴까요?
    }
    .ok = 돌아가기

main-remove-files = 파일 { $n }개를 뺄까요?
    .ok = 빼기

main-remove-some = 선택한 것을 뺄까요? ({ $n }개)

main-off-files = 파일 { $n }개를 끌까요?
    .ok = 그래도 끄기

main-needed-by = ‘{ $name }’ 모드가 필요한 모드: { $users }. 이 모드가 없으면 그것들은 작동하지 않아요.

main-worlds-risk = ‘{ $name }’ 모드로 { $place }에서 플레이했어요. 이 모드 없이 들어가면 거기에 있는 이 모드의 것들(건물, 물건, 생물)이 영영 사라져요. 아직 들어가지만 않으면 잃은 건 없어요. 모드는 되돌릴 수 있어요.

main-update-line = { $name }: 지금 { $from }, 새 버전 { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = 변경 { $n }개를 할까요?
    .ok = 변경하기
main-group-off = Modivi가 직접 못 고치는 것 — 끌 수 있어요
main-changes-left = 버튼이 없는 문제가 { $n }개 더 있어요. 어떻게 하면 되는지는 ‘{ main-nav-home }’의 문제에 적혀 있어요.
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = ‘{ $name }’ 빼기 ({ $file })
main-change-off = ‘{ $name }’ 끄기
main-change-on = ‘{ $name }’ 켜기
# $to: the new version (may end with a mark like " (베타)").
main-change-update = ‘{ $name }’을(를) { $to }(으)로 업데이트
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = 설정 파일 { $file } 변경
main-change-other = 다른 수정

main-switch-stopped = 모드는 건드리지 않았어요. 런처가 이전 게임 버전 그대로예요

main-failed-error = 안 됐어요: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms

main-check-counts = 모드 { $mods }, 라이브러리 { $libraries }, 리소스 팩 { $packs }, 셰이더 { $shaders }, 데이터 팩 { $datapacks }, Modrinth에 있는 것 { $known }

main-check-offline = Modrinth를 쓸 수 없어요: { $error }

main-check-error = 오류

main-check-warning = 주의

main-check-info = 정보

main-check-update = 업데이트

main-check-crash = 튕김

main-check-page = 모드 페이지: { $url }
main-check-site = { $loader } 사이트: { $url }

main-check-not-in-all = ‘모두 업데이트’에 들어 있지 않아요

main-check-came-back = 전에 사라졌다가 다시 나타났어요

main-check-quiet = 다시 안 생겼어요. 그 뒤 무사히 한 게임: { $n }번

main-check-suspects = 의심스러운 것: { $names }

main-check-changed = 마지막 게임({ $game }) 뒤로 바뀐 것: { $list }

main-check-unchanged = 마지막 게임({ $game }) 뒤로 바뀐 것: 없음

main-check-button = 버튼

main-task-install = { $name } 설치
main-task-installs = 모드 { $n }개 설치
main-task-updates = 모드 { $n }개 업데이트
main-task-undo = { history-undo }
main-task-changes = 변경 { $n }개
main-why-version = 이건 게임 { $was }용이었는데, 지금은 { $now }이(가) 설치되어 있어요. 모드 목록을 확인하세요. 새 버전용 업데이트가 거기 있을 거예요.

main-play-after = 먼저 대기열에 있는 것을 설치한 다음 런처를 알아서 열게요.
main-play-after-set = 다 설치되면 게임이 알아서 열려요. 한 번 더 누르면 열지 않을게요.
main-game-named = 설치 설정: { $game }
main-why-needed = 이제 ‘{ $name }’이(가) 필요한 모드: { $users }. 그래도 빼려면 모드 목록에서 ‘{ pages-remove }’를 한 번 더 누르세요.

main-task-new-install = 설치 설정 ‘{ $name }’ 만들기

main-why-copies-before = 그 전에 세계를 복사하지 못해서 그다음은 아무것도 바꾸지 않았어요.
main-why-undo-before = 이 앞의 변경이 끝까지 되돌려지지 않아서, 파일이 섞이지 않도록 나머지는 건드리지 않았어요. 되돌리지 않은 것: 변경 { $n }개. ‘{ history-title }’에서 다시 되돌릴 수 있어요.

main-task-key = 키 설정 변경

main-task-distance = 렌더 거리와 시뮬레이션 거리 변경

main-task-move = Minecraft { $mc } 버전으로 넘어가기
main-task-copy-world = 세계 ‘{ $name }’의 사본
main-task-world-back = 사본으로 되돌리는 세계 ‘{ $name }’
main-worlds-stopped = 세계는 사본으로 되돌리지 않았어요. 먼저 나머지를 모두 되돌려야 해요
