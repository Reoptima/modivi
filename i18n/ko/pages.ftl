pages-remove = 빼기

pages-switch-on = 켜기
    .tip = 다시 켜요. 파일은 어디에도 가지 않았으니 다시 작동해요.

pages-switch-off = 끄기
    .tip = 파일을 지우지 않고 꺼요. 같은 스위치로 다시 켤 수 있어요.

pages-other-versions = 다른 버전

pages-update = 업데이트{ $tag }

pages-new-version-tip = 새 버전: { $version }

pages-try-off-tip = 지우지 않고 꺼요. 튕김이 없어지면 그 모드 탓이에요. 버튼 하나로 다시 켤 수 있어요.

pages-pill-off = 꺼짐

pages-pill-gone = Modrinth에서 내려감

pages-pill-unknown = Modrinth 아님

pages-opens-in-browser = 브라우저에서 열려요

pages-tab-mods = 모드

pages-tab-mods-about = 모드는 게임에 새로운 것을 더해 줘요. 모드를 누르면 이미지와 설명이 있는 페이지가 열려요.

pages-tab-libraries = 라이브러리

pages-tab-libraries-about = 라이브러리예요. 스스로는 아무것도 더하지 않지만, 이게 없으면 다른 모드가 작동하지 않아요.

pages-tab-packs = 리소스 팩

pages-tab-packs-about = 그림과 소리를 바꿔요. 지금 게임에서 쓰는 팩은 오른쪽 스위치가 초록색이에요.

pages-tab-shaders = 셰이더

pages-tab-shaders-about = 예쁜 빛과 그림자를 만들어요 (Iris 모드가 필요해요). 한 번에 하나만 켤 수 있어요.

pages-tab-datapacks = 데이터 팩

pages-tab-datapacks-about = 세계 안에 들어 있어요. 세계마다 따로 있어요. 게임 안에서 켜요 (세계를 만들 때 고르거나 /datapack 명령으로요).

pages-tab-crashes-about = 튕김 보고서를 분석해요. 뭐가 고장 났는지, 어떤 모드가 관련 있는지, 뭘 해 볼지요. 똑같은 튕김은 한데 모아요.

pages-tab-upgrade = 게임 새 버전

pages-tab-upgrade-about = Minecraft를 업데이트할 건가요? 새 버전용으로 어떤 모드가 벌써 나왔는지 미리 확인하세요. 준비가 되면 버튼 하나로 넘어갈 수 있어요.

pages-state-errors = 게임이 실행되지 않을 수 있어요

pages-state-errors-text = 문제가 { $n }개 있어요. { $how ->
        [all] 문제마다 오른쪽에 버튼이 있고, 누르면 고쳐져요.
        [off] 문제마다 오른쪽에 버튼이 있어요. Modivi가 직접 못 고치는 건 버튼으로 끌 수 있어요. 모드는 그대로 있고, 나중에 다시 켤 수 있어요.
       *[some] 오른쪽에 버튼이 있는 문제는 누르면 고쳐져요. 나머지는 문제 안에 어떻게 하면 되는지 적혀 있어요.
    }

pages-state-crashed = 게임이 최근에 튕겼어요

pages-state-crashed-text = ‘튕김’을 확인해 보세요. 뭐가 고장 났는지, 누가 관련 있는지, 뭘 해 볼지 알려 줘요.

pages-state-warns = 고칠 게 있어요

pages-state-warns-text = { $how ->
        [some] 게임은 아마 실행되겠지만, 고치면 좋은 것이 있어요.
       *[other] 게임은 아마 실행되겠지만, 고치면 좋은 것이 있어요. 아래 문제마다 버튼이 있어요.
    }
pages-off-tip = 이건 Modivi가 직접 고칠 수 없어요. 모드는 꺼지고 파일은 그대로 있어요. ‘{ main-nav-build }’에서 스위치로 다시 켤 수 있어요.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = 게임을 찾을 수 없어요
pages-state-missing-text = 런처에서 Minecraft 버전을 선택하고 한 번 이상 실행해 주세요.
pages-state-ok = 게임할 준비가 됐어요

pages-state-ok-text = 게임이 문제없이 실행될 거예요.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = 일반 Minecraft가 실행돼요. 모드는 폴더에 그대로 있지만 작동하지 않아요.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = 망가진 파일은 없어요. Minecraft 1.12 이하의 모드에 무엇이 빠졌는지는 Modivi가 알 수 없어요. 모드 안에 적혀 있지 않을 때가 있기 때문이에요.

pages-home-play = 플레이

pages-home-play-anyway = 그래도 플레이

pages-home-fix-all = 모두 고치기
    .tip = 고정한 모드와 대기 중인 변경을 제외하고 가능한 문제를 해결해요.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = 고치기

pages-home-crash-look = 튕김 살펴보기

pages-home-todo = 할 일

pages-home-crash = 게임이 튕겼어요: { $when }
    .text = 분석이 벌써 끝났어요. 뭐가 고장 났는지, 뭘 해 볼지 알려 줘요.
    .button = 살펴보기

pages-ups-new = 새 버전이 나왔어요: { $n }개
    .text = 업데이트하기 전에 다른 모드와 맞는 것이 어떤 것인지 확인할게요.
    .button = 확인하고 업데이트
pages-ups-can = { $kind ->
        [mods] 업데이트할 수 있는 모드: { $n }개
        [packs] 업데이트할 수 있는 리소스 팩: { $n }개
        [shaders] 업데이트할 수 있는 셰이더: { $n }개
        [datapacks] 업데이트할 수 있는 데이터 팩: { $n }개
       *[files] 업데이트할 수 있는 파일: { $n }개
    }
    .text = { $held ->
        [0] 꼭 안 해도 돼요. 업데이트하기 전에 새로운 점을 보여 줄게요.
       *[other] 다른 새 버전 { $held }개는 아직 다른 모드와 맞지 않아요.
    }
    .button = 업데이트 ({ $n })
pages-ups-held = 아직 맞지 않는 새 버전: { $n }개
    .text = 다른 모드와 함께 작동하지 않아요. 새로운 것이 나오면 다시 확인할게요.
    .button = 왜요?
    .tip = 어떤 모드 때문인지, 무엇을 할 수 있는지 보여 줄게요
pages-ups-look = 보기
pages-held = 새 버전이 아직 맞지 않아요
    .tip = { $version } 버전은 다른 모드와 함께 작동하지 않아요. 누르면 이유를 보여 줄게요.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = 업데이트 { $all }개 중 { $n }개 선택
    .text = 업데이트하기 전에 새로운 점을 보여 줄게요.
    .button = 선택한 것 업데이트 ({ $n })

pages-home-worlds = 내 세계
    .about = 세계마다 어떤 모드가 필요한지 기억해요
    .folder = 세계 폴더: ‘{ $folder }’

pages-home-played = 마지막 플레이: { $when }

pages-home-world-open = 편집 / 확인
pages-home-world-ok = 모드가 모두 있어요
    .tip = 이 세계에서 플레이할 때 쓴 모드가 모두 설치되어 있고 켜져 있어요.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = 모드가 필요해요
    .tip = 모드 없이 이 세계에 들어가지 마세요. 모드의 것이 모두 사라져요. 먼저 위에서 모드가 있는 게임 버전을 고르세요.

pages-home-world-lacking = 모드가 { $n }개 없어요
    .tip = 지금은 이 세계에 들어가지 마세요. 이 모드들의 것이 모두 사라져요. 필요한 모드: { $names }. 고치는 버튼은 위쪽 ‘할 일’에 있어요.

pages-home-last = { $what } — { $when }

pages-home-undo = 되돌리기
    .tip = 원래대로 되돌려요. 그 전에 무엇이 돌아오는지 보여 줄게요.

pages-home-history = 기록 모두 보기

pages-build-about = { $game }에 설치된 모든 것

pages-build-add = 새로 추가
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = 파일에서 모드…
    .tip = 내 모드를 .jar 파일에서 설치할게요. 예를 들어 제작자 사이트에서 받은 파일이요. 먼저 확인하고 그다음에 물어볼게요. 파일을 창에 끌어다 놓아도 돼요.
pages-build-file-pack = 파일에서 리소스 팩…
    .tip = .zip 파일에서 리소스 팩을 설치할게요. 예를 들어 제작자 사이트에서 받은 파일이요. 원래 파일은 그대로 남아요. 파일을 창에 끌어다 놓아도 돼요.
pages-build-file-shader = 파일에서 셰이더…
    .tip = .zip 파일에서 셰이더를 설치할게요. 예를 들어 제작자 사이트에서 받은 파일이요. 원래 파일은 그대로 남아요. 파일을 창에 끌어다 놓아도 돼요.

pages-show-updates-n = 업데이트 있음 · { $n }

pages-update-all = 모두 업데이트 ({ $n })
    .tip = 이 탭에서 켜진 파일을 업데이트해요. 먼저 변경 사항을 보여 드릴게요.

pages-libraries-fold = 라이브러리 · { $n }
    .show = 보기
    .hide = 숨기기

pages-notes = 알아 두면 되는 것: 그냥 둬도 돼요

pages-notes-hint = 빼고 싶은 것에 체크하세요. 여러 개를 한꺼번에 골라도 돼요

pages-notes-unused = 필요 없는 라이브러리
    .count = 필요 없는 라이브러리 { $n }개
    .why = 다른 모드를 위한 것인데, 지금은 쓰는 모드가 없어요. 빼도 돼요.

pages-notes-unknown = Modrinth에 없는 모드
    .count = Modrinth에 없는 모드 { $n }개
    .why = CurseForge나 GitHub나 만든 사람의 사이트에서 직접 받았나요? 그렇다면 괜찮아요. 기억이 안 나면 빼는 게 좋아요.

pages-notes-old = 오랫동안 업데이트되지 않은 모드
    .count = 오랫동안 업데이트 없음 { $n }개
    .why = 잘 돌아가는 동안은 괜찮아요. 작동하지 않으면 ‘{ care-similar }’ 버튼으로 대신할 모드를 찾을 수 있어요.

pages-notes-rest = 나머지
    .count = { $alone ->
        [yes] 알림 { $n }개
       *[no] 그 밖에 { $n }개
    }

pages-notes-years = { $years }년도 더 전

pages-notes-archived = 더 이상 개발되지 않아요

pages-notes-folder = ‘{ $mods }’ 폴더 안의 ‘{ $folder }’ 폴더
    .why = 모드가 { $n }개 있어요. 게임은 안쪽 폴더에서는 모드를 불러오지 않아요

pages-notes-loader = { $loader } { $version } 버전이 나왔어요
    .why = 지금은 { $have } 버전이에요.{ $how ->
        [launcher] {" "}설치는 { $launcher }에서 해요. 업데이트는 인스턴스 설정에서 할 수 있어요.
        [own] {" "}이 게임 버전은 직접 설정한 것 같아서 Modivi가 바꾸지 않아요. 설치 프로그램을 쓰면 추가한 것이 없는 새 버전이 옆에 생겨요.
       *[here] {""}
    } 꼭 업데이트할 필요는 없지만, 새 모드 중에는 이 새 버전이 필요한 것도 있어요

pages-notes-format = { $kind ->
        [data] ‘{ $world }’ 세계의 데이터 팩이에요. 다른 게임 버전용이라 작동하지 않을 수 있어요. 지금은 꺼져 있어요
       *[pack] 다른 게임 버전용이라 일부 그림이 이상하게 보일 수 있어요. 지금은 꺼져 있어요
    }

pages-notes-over = ‘{ $other }’ 리소스 팩의 그림 { $n }개를 덮어써요. 괜찮아요. 팩은 원래 그렇게 작동해요

pages-notes-server = 서버 전용이에요. 보통 게임에서는 아무 일도 하지 않아요
pages-notes-clash = ‘{ $other }’ 모드와 함께 쓰면 문제가 생길 수 있어요. 둘 중 하나를 만든 사람이 그렇게 적었어요
pages-notes-stray = ‘{ $folder }’ 폴더에 있어요. 게임에 필요하지 않고, 방해도 되지 않아요
pages-notes-gone = 게임에서 켜져 있는데 파일이 없어요. 게임이 시작할 때 목록에서 알아서 빼요

pages-notes-similar-tip = 모드 페이지에서 비슷한 모드가 있는 곳을 열어요

pages-remove-tip = 파일은 지워지지 않아요. ‘{ history-title }’에서 되돌릴 수 있어요.

pages-issue-mod-page = 모드 사이트

pages-issue-mod-page-tip = 모드 파일에 적힌 사이트를 브라우저에서 열어요:
    { $url }

pages-issue-loader-site = { $loader } 사이트

pages-issue-loader-site-tip = 브라우저에서 { $loader } 사이트를 열어요. 거기서 설치 프로그램을 내려받아 실행하고 { $place ->
        [server] { common-install-server }를 고른 다음 이 서버의 폴더를 골라 주세요. 폴더가 비어 있지 않다고 알려 주는데, 괜찮아요
       *[game] { common-install-client }를 골라 주세요
    }. 모드는 있던 자리에 그대로 남아요.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = 브라우저에서 { $loader } 사이트를 열어요. 거기서 설치 프로그램을 내려받아 실행하면 런처에서 이 버전 옆에 새 버전이 생겨요. 모드는 있던 자리에 그대로 남아요.
    { $url }

pages-search-hint = { $tab ->
    [packs] 리소스 팩에서 찾기 ({ $keys })
    [shaders] 셰이더에서 찾기 ({ $keys })
    [datapacks] 데이터 팩에서 찾기 ({ $keys })
   *[mods] 모드에서 찾기 ({ $keys })
}
pages-found = { $all }개 중 { $shown }개 표시
pages-found-layout = { $all }개 중 { $shown }개 표시. 다른 키보드 배열이 켜져 있었던 것 같아요. ‘{ $query }’(으)로 찾을게요.

pages-show-all = 전체

pages-show-updates = 업데이트 있음

pages-show-off = 꺼진 것

pages-show-unknown = Modrinth 아님

pages-mismatch = 모드 하나에 다른 Minecraft 버전이 필요해요.
pages-clash = 모드 두 개를 함께 쓸 수 없어요.
pages-separate = 일반 업데이트예요. { $name } 문제는 그대로 남아요.
pages-problems = 문제 있음
pages-no-problems = 문제가 없어요
pages-sort-problems = 문제 먼저
pages-review = 살펴보기
pages-later = 나중에 하기
pages-sort-name = 이름순

pages-sort-newest = 새것 먼저

pages-sort-biggest = 큰 것 먼저
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = 보기 방식

pages-view-list = 그냥 목록

pages-view-series = 시리즈와 확장

pages-view-authors = 만든 사람별

pages-view-categories = 분류별

pages-bulk-hint = — 체크하면 여러 개를 한꺼번에 켜고, 끄고, 업데이트할 수 있어요

pages-bulk-update = 업데이트 ({ $n })

pages-empty-none = { $tab ->
    [packs] 아직 리소스 팩이 없어요
    [shaders] 아직 셰이더가 없어요
    [datapacks] 아직 데이터 팩이 없어요
   *[mods] 아직 모드가 없어요
}
pages-empty-find = { $tab ->
    [packs] 리소스 팩 찾기
    [shaders] 셰이더 찾기
    [datapacks] 데이터 팩 찾기
   *[mods] 모드 찾기
}
pages-empty-found = { $tab ->
    [packs] ‘{ $query }’에 맞는 리소스 팩이 없어요
    [shaders] ‘{ $query }’에 맞는 셰이더가 없어요
    [datapacks] ‘{ $query }’에 맞는 데이터 팩이 없어요
   *[mods] ‘{ $query }’에 맞는 모드가 없어요
}
    .text = 철자를 확인하거나 Modrinth에서 새로운 것을 찾아보세요.
pages-empty-found-in = { $tab ->
    [packs] ‘{ $filter }’ 중에 ‘{ $query }’에 맞는 리소스 팩이 없어요
    [shaders] ‘{ $filter }’ 중에 ‘{ $query }’에 맞는 셰이더가 없어요
    [datapacks] ‘{ $filter }’ 중에 ‘{ $query }’에 맞는 데이터 팩이 없어요
   *[mods] ‘{ $filter }’ 중에 ‘{ $query }’에 맞는 모드가 없어요
}
pages-empty-show = { $show ->
    [updates] 업데이트가 없어요. 모두 최신이에요
    [off] 꺼진 것이 없어요. 모두 켜져 있어요
   *[unknown] 모두 Modrinth에 있어요
}
pages-empty-show-all = 모두 보기
pages-empty-all = { $tab ->
    [packs] 모든 리소스 팩에서 찾기 ({ $n })
    [shaders] 모든 셰이더에서 찾기 ({ $n })
    [datapacks] 모든 데이터 팩에서 찾기 ({ $n })
   *[mods] 모든 모드에서 찾기 ({ $n })
}
pages-empty-clear = 검색 지우기
pages-empty-catalog = Modrinth에서 ‘{ $query }’ 찾기

pages-group-world = ‘{ $name }’ 세계

pages-group-series = ‘{ $name }’ 시리즈

pages-group-addons = ‘{ $name }’ 모드와 확장

pages-group-other-authors = 다른 사람이 만든 것

pages-group-no-category = 분류 없음

pages-group-alone = 따로 있는 것

pages-row-spare = 필요 없는 사본: 옆에 { $version } 버전이 있어요. 게임은 하나만 써요
pages-row-not-mod = 모드 같지 않아요. 게임이 불러오지 않아요
pages-row-not-mod-why = 모드 같지 않아요. 게임이 불러오지 않아요 ({ $why })

pages-row-unused = 지금은 필요한 모드가 없어요

pages-row-needed = 필요한 모드: { $names }

pages-row-remove-tip = 백업으로 옮겨요. ‘{ history-title }’에서 되돌릴 수 있어요.
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = 튕긴 적이 없어요

pages-crashes-none-text = 게임이 튕기면 여기에 뭐가 고장 났는지, 어떤 모드가 관련 있는지, 뭘 해 볼지 나타나요.

pages-crashes-calm = 지금은 조용해요

pages-crashes-calm-text = 최근 튕김은 다시 생기지 않았어요. 혹시 모르니 그때 일어난 일을 아래에 보여 줄게요.

pages-crashes-fresh = 게임이 최근에 튕겼어요: 원인 { $n }가지

pages-crashes-fresh-text = 똑같은 튕김은 한데 모아요. 튕김마다 뭐가 고장 났는지, 어떤 모드가 관련 있는지, 뭘 해 볼지 있어요.

pages-crashes-old = 오래된 튕김 — 다시 생기지 않았어요 ({ $n })
pages-crashes-new = 게임이 튕겼어요. 뭐가 고장 났는지, 뭘 해 볼지는 ‘{ main-nav-crashes }’에서 볼 수 있어요.
pages-crashes-new-startup = 게임이 실행되지 않았어요. 이유와 해결 방법은 ‘{ main-nav-crashes }’에서 볼 수 있어요.

pages-crash-report = 게임이 튕겼어요{ $n ->
        [1] {""}
       *[other] {" "}({ $n }번)
    }

pages-crash-startup = 게임이 실행되지 않았어요{ $n ->
        [1] {""}
       *[other] {" "}({ $n }번)
    }

pages-crash-driver = 그래픽 드라이버에 문제가 생겼어요{ $n ->
        [1] {""}
       *[other] {" "}({ $n }번)
    }

pages-crash-memory-out = 컴퓨터 메모리가 모자랐어요{ $n ->
        [1] {""}
       *[other] {" "}({ $n }번)
    }

pages-crash-open-log = 로그 열기

pages-crash-open-report = 보고서 열기

pages-crash-open-tip = 메모장으로 열려요

pages-crash-open-gz-tip = 압축된 파일이라서 폴더에서 보여 줄게요

pages-crash-where = 고장 난 곳: { $kind ->
        [block] 블록
        [mob] 몹
        [item] 아이템
       *[picture] 그림
    } ‘{ $name }’

pages-crash-suspects = 관련 있는 모드

pages-crash-pack = 리소스 팩: 게임이 고장 난 곳을 바꾸는 팩이고, 그때 켜져 있었어요

pages-crash-pack-off-tip = 게임 설정에서 이 팩을 꺼요. 버튼 하나로 다시 켤 수 있어요.

pages-crash-calm = 그 뒤로 { $n }번 더 플레이했는데 튕기지 않았어요.

pages-crash-after = 변경 뒤부터 튕기기 시작했어요 ({ $ago }): { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}그리고 { $rest }개 더
    }. 그 변경 전에는 잘 됐다면 원래대로 되돌리세요.

pages-crash-undo = 원래대로 되돌리기

pages-crash-changed-since = 그 튕김 뒤에 모드를 바꿨어요 ({ $ago }). 게임에 들어가서 다시 생기는지 확인해 보세요.

pages-crash-later = 그 뒤에도 게임은 실행됐지만, 세계에 들어가서 무사히 나온 게임은 아직 없어요. 그런 게임이 생기면 이 튕김은 오래된 쪽으로 가요.

pages-crash-came-back = 이 튕김은 전에 사라졌다가 다시 나타났어요.

pages-crash-details = 세부 정보
pages-crash-hide = 홈에서 숨기기
pages-crash-show = 홈에 다시 표시
pages-crash-started = 그 후 게임이 정상적으로 시작됐어요.

pages-crash-shaders = 튕길 때의 셰이더: { $list }

pages-crash-shaders-off = 꺼져 있었어요

pages-crash-memory = 게임이 쓸 수 있던 메모리: 최대 { $memory }

pages-crash-mib = MB

pages-crash-times = 언제: { $list }

pages-changed-none = 마지막으로 튕기지 않은 게임({ $calm }) 뒤로 모드와 리소스 팩이 바뀌지 않았어요.

pages-changed-head = 마지막으로 튕기지 않은 게임({ $calm }) 뒤로 바뀐 것

pages-changed-pack-on = 켠 리소스 팩: ‘{ $name }’

pages-changed-pack-off = 끈 리소스 팩: ‘{ $name }’

pages-changed-added-mod = 추가한 모드: ‘{ $name }’ { $version }

pages-changed-added-library = 추가한 라이브러리: ‘{ $name }’ { $version }

pages-changed-removed-mod = 뺀 모드: ‘{ $name }’

pages-changed-removed-library = 뺀 라이브러리: ‘{ $name }’

pages-changed-version = ‘{ $name }’: 전에는 { $then }, 지금은 { $now }

pages-changed-suspect = 이 모드도 튕김과 관련 있어요

pages-changed-versions-tip = 돌아갈 수 있는 이전 버전: { $version }

pages-changed-more = 변경 { $n }개 더

pages-tip-memory = { $gb } GB로 정하기

pages-tip-memory-tip = 런처의 내 설치 설정에서 메모리를 바꿔요. ‘{ history-title }’에서 되돌릴 수 있어요.

pages-tip-copy-path = 경로 복사

pages-tip-copied = 복사했어요

pages-tip-graphics = 그래픽 설정

pages-tip-graphics-tip = Windows 그래픽 설정이 열려요

pages-tip-versions-tip = 이 모드의 다른 버전을 설치해요

pages-tip-cleanup-tip = 무엇이 공간을 얼마나 차지하는지 보고, 오래된 것을 지워요

pages-why-named = 모드 로더가 이 모드를 지목했어요

pages-why-owner = { $kind ->
        [block] 이 모드의 블록이에요
        [mob] 이 모드의 몹이에요
        [item] 이 모드의 아이템이에요
        [picture] 이 모드의 그림이에요
       *[other] 이 모드의 것이에요
    }

pages-why-code = 오류가 났을 때 이 모드의 코드가 실행되고 있었어요

pages-why-mixin = 게임이 고장 난 곳에 자기 코드를 끼워 넣었어요

pages-why-engine = 거의 모든 오류가 이 모드를 지나가요. 스스로 잘못하는 일은 드물어요

pages-why-gone = 지금은 설치돼 있지 않아요

pages-why-updated = 그 뒤에 업데이트됐어요 (전에는 { $then }, 지금은 { $now })

pages-authors-looking = 모드를 만든 사람들이 이 오류를 아는지 찾는 중…

pages-authors-search = 만든 사람 쪽에서 찾기

pages-authors-search-tip = 모드의 GitHub 페이지에서 비슷한 오류 보고를 찾아봐요

pages-authors-error = 안 됐어요: 만든 사람 쪽을 찾아보지 못했어요 ({ $error })

pages-authors-none = 만든 사람 쪽에 비슷한 보고는 없어요.

pages-authors-open = 모드의 문제 페이지 열기

pages-authors-open-tip = 거기서 만든 사람들에게 튕김을 알릴 수 있어요

pages-authors-known = 모드를 만든 사람들도 이 오류를 알고 있어요

pages-authors-alike = 만든 사람 쪽에 비슷한 보고가 있어요. 이것일 수도 있어요

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] 아직 고치지 않았어요
        [fixed] 고쳤다고 표시됐어요. 새 모드 버전이 도움이 돼요
       *[closed] 고치지 않고 닫혔어요
    } · { $when }에 업데이트

pages-settings-mod-tip = 이 모드의 설정이에요. 모드 자체에 있는 것과 같아요.

pages-settings-shader-tip = 이 셰이더의 설정이에요. Iris에 있는 것과 같아요.

pages-one-shader = 셰이더를 하나만 선택하세요. 한 번에 하나만 쓸 수 있어요.

pages-fix-wait = 이미 대기 중이거나 모드 버전이 고정되어 있어요.
