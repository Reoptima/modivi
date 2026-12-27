
upgrade-loading = 어떤 게임 버전이 나왔는지 알아보는 중…

upgrade-error = 안 됐어요: 버전 목록을 알아내지 못했어요 ({ $error })


upgrade-newest = 이미 가장 새로운 게임 버전이에요 ({ $version }). 확인할 게 없어요.

upgrade-target = 새 버전:

upgrade-check = 확인

upgrade-snapshots = 시험용 버전도 보기

upgrade-snapshots-tip = 스냅샷과 사전 출시 버전이에요. 정식 버전 전에 나와요.

upgrade-ok = { $version } 버전으로 넘어가도 돼요

upgrade-ok-text = 모드 { $out }개는 이미 이 버전용이 나왔어요{ $likely ->
        [0] {""}
       *[other] , 나머지 { $likely }개는 아마 그대로 실행돼요
    }.

# In place of it when there are no mods.
upgrade-ok-none = 이 게임에는 모드가 없어서 확인할 게 없어요.
upgrade-wait = Minecraft { $version }용 모드가 아직 다 준비되지 않았어요

upgrade-wait-text = { $all }개 중 { $out }개가 나왔어요{ $likely ->
        [0] {""}
       *[other] , { $likely }개는 아마 그대로 실행돼요
    }. 모드 { $wait }개는 아직 실행되지 않아요. 기다려도 되고, 그것들을 끄고 먼저 넘어가도 돼요.

upgrade-go-title = { $version } 버전으로 넘어가기

upgrade-go-about = 나온 것은 업데이트하고, 새 버전에서 실행되지 않을 것은 끄고, 런처를 바꿀게요. 먼저 보여 주고 물어볼게요. 버튼 하나로 되돌릴 수 있어요.

upgrade-go-no-loader = { $loader }의 { $version } 버전이 아직 나오지 않아서 아직 넘어갈 수 없어요.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Modivi가 버튼 하나로 바꿀 수 있는 건 Fabric이나 Quilt가 있는 게임뿐인데, 이 게임에는 모드 로더가 없어요. 런처에서 { $version } 버전을 고르기만 하면 돼요.
upgrade-go-only-fabric-quilt = 버튼 하나로 넘어가는 건 Fabric과 Quilt에서만 할 수 있어요.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = 이 게임 버전은 직접 설정한 것 같아요. 추가한 것이 사라질 수 있어서 제가 바꾸지 않아요. { $loader } 설치 프로그램을 쓰면 런처에 새 버전이 따로 생기고, 이 버전은 그대로 남아요.
upgrade-go-theirs = 이 게임의 버전은 { $launcher }에서 바꿔요. 인스턴스 설정에 있어요. 새 버전용 모드는 그다음에 여기서 업데이트하면 돼요. 나란히 새로 만드는 것도 거기서 해요.

upgrade-go-prism = 이 인스턴스의 버전은 { $launcher }에서 직접 바꿔요. 대신 { $version } 버전과 내 모드가 든 새 인스턴스를 Modivi가 나란히 설치할 수 있어요.
upgrade-go-beside = { beside-way }…
upgrade-go = { $version } 버전으로 넘어가기…

upgrade-bar-tip = 초록색은 이미 나왔고, 파란색은 아마 실행돼요. 주황색은 아직 안 되고, 회색은 몰라요.

upgrade-library = 라이브러리
upgrade-held = 필요한 { $library }: 아직 안 나왔어요

upgrade-version = 버전 { $version }

upgrade-packs = 리소스 팩: { $all }개 중 { $ok }개에 새 버전이 나왔어요 (팩은 업데이트 없이도 자주 작동해요).

upgrade-shaders = 셰이더: { $all }개 중 { $ok }개에 새 버전이 나왔어요 (셰이더는 업데이트 없이도 자주 작동해요).

upgrade-ready-out = 나왔어요
    .sub = 맞는 버전이 있어요
    .about = 나왔어요: 새 게임 버전에 맞는 것이 있어요

upgrade-ready-likely = 아마 실행돼요
    .sub = 그대로 실행돼요
    .about = 아마 실행돼요: 만든 사람이 새 버전을 막지 않았지만, 확실하진 않아요

upgrade-ready-not-yet = 아직 아니에요
    .sub = 아직 실행되지 않아요
    .about = 아직 안 나왔어요: 새 버전이 나올 때까지는 실행되지 않아요

upgrade-ready-unknown = 몰라요
    .sub = Modrinth에 없어요
    .about = 몰라요: Modrinth에 없어요. 만든 사람의 사이트에서 확인해 보세요

upgrade-switch = Minecraft { $mc } 버전으로 넘어갈까요?
    .ok = { $mc } 버전으로 넘어가기

upgrade-switch-test = 이건 게임의 시험용 버전이에요. 오류가 많고, 이 버전용 모드는 드물어요.

upgrade-switch-worlds = { $place }에는 { $mc }용이 아직 없는 모드의 물건이 있어요. 그 모드가 나올 때까지 새 버전에서는 들어가지 마세요. 들어가면 그 물건들이 영영 사라져요.

upgrade-switch-up = 업데이트
    .card = 업데이트해요
    .short = 맞는 버전이 있어요
    .about = { $mc }용으로 만든 버전을 Modrinth에서 받을게요. 옛 파일은 백업으로 가요.

upgrade-switch-keep = 그대로 두기
    .card = 그대로 둬요
    .short = 아마 실행돼요
    .about = 이 모드들은 건드리지 않아요. 각각 이유가 적혀 있어요. 아마 그대로 실행되겠지만 확실하진 않아요.

upgrade-switch-off = 끄기
    .card = 꺼요
    .short = 아직 실행되지 않아요
    .about = 새 버전이 아직 없고, 옛 버전은 새 게임에서 실행되지 않아요. 파일은 그대로 있어요. 새 버전이 나오면 켜세요. 체크를 해제하면 모드가 켜진 채로 남고, 게임은 아마 실행되지 않을 거예요.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — 필요한 { $library }: 아직 안 나왔어요
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — 새 모드, 없으면 작동하지 않는 모드: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = 일부만 확인함, 파일의 일부를 미리 읽지 못했어요: { $names }

upgrade-step-worlds =
    세계를
    복사해요
    .tip = 넘어가기 전에 체크한 세계의 사본을 만들어요. 하나라도 실패하면 넘어가지 않아요.
upgrade-step-loader =
    { $name } { $loader }
    { $mc }용
    .tip = 새 버전에 맞는 모드 로더를 설치하고, 런처의 내 설치 설정이 그 로더를 쓰게 바꿀게요. 메모리와 다른 설정은 그대로예요.

upgrade-step-mods =
    모드를 업데이트하고
    필요하면 꺼요
    .tip = 새 버전은 Modrinth에서만 받고 확인해요. 아무것도 지우지 않아요. 옛 파일은 백업으로 가고, 끈 모드는 폴더에 남아요.

upgrade-step-play =
    ‘플레이’를 누르면
    런처가 게임을 받아요
    .tip = { $mc } 게임 자체는 ‘플레이’를 누르면 런처가 받아요. 몇 분 걸려요.

upgrade-step-undo =
    마음이 바뀌면
    ‘되돌리기’
    .tip = ‘{ history-title }’에서 버튼 하나로 모두 돌아와요. 새 버전에서 이미 연 세계는 넘어가기 전에 만든 사본으로 돌아와요.

upgrade-window-how = 이렇게 해요

upgrade-window-mods = 모드는 어떻게 될까요


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
