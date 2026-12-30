scan-profile-plain = { $mc } — 모드 없음

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = 모드 없는 게임

scan-file-not-pack = 팩이 아니에요

scan-file-broken = 파일이 망가졌어요
# Temporary read failure during a scan, also shown when sharing.
scan-unread = { $file } 파일을 읽지 못했어요. 잠시 후 다시 확인하세요.
scan-unread-short = 아직 파일을 읽지 못했어요

scan-file-not-resourcepack = 리소스 팩이 아니에요 (팩이 들어 있는 압축 파일일 수 있어요)

scan-file-not-shader = 셰이더가 아니에요

scan-file-not-datapack = 데이터 팩이 아니에요
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = Paper와 Spigot 서버용 플러그인이고, 모드가 아니에요

scan-folder-mods = 모드

scan-folder-packs = 리소스 팩

scan-folder-shaders = 셰이더

scan-folder-datapacks = 데이터 팩
scan-folder-plugins = 플러그인

scan-folder-world = ‘{ $world }’ 세계의 데이터 팩

scan-fix-remove = 빼기

scan-fix-remove-old = 오래된 것 빼기

scan-fix-remove-name = ‘{ $name }’ 빼기

scan-fix-update = ‘{ $name }’ 업데이트

scan-fix-loader = { $loader }을(를) { $version } 버전으로 업데이트

scan-fix-download = ‘{ $name }’ 받기

scan-fix-replace = { $version } 버전으로 바꾸기

scan-library-off = 다른 모드에 필요한 ‘{ $name }’ 모드가 꺼져 있어요.
scan-library-choice = ‘{ $mod }’에 필요한 모드를 선택할 수 없어요. 목록에서 꺼진 모드를 확인하세요.
scan-enable-changed = 모드를 켤 수 없어요. 게임과 파일을 다시 확인하세요.
scan-fix-enable = ‘{ $name }’ 켜기
scan-fix-off = ‘{ $name }’ 끄기
scan-fix-keep-on = 켜진 채로 두기

scan-fix-config-back = 원래대로 되돌리기

scan-fix-config-reset = 설정 초기화

scan-loader-new = { $loader }의 새 버전이 나왔어요: { $version } (지금은 { $have } 버전이에요). 꼭 업데이트할 필요는 없지만, 새 모드 중에는 이 새 버전이 필요한 것도 있어요.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = { $loader }의 새 버전이 나왔어요: { $version } (지금은 { $have } 버전이에요). 이 게임 버전은 직접 설정한 것 같아요. 추가한 것이 사라지지 않도록 Modivi는 이 버전을 바꾸지 않아요. 사이트의 설치 프로그램을 쓰면 추가한 것이 없는 새 버전이 옆에 생겨요. 꼭 업데이트할 필요는 없지만, 새 모드 중에는 이 새 버전이 필요한 것도 있어요.

scan-loader-new-other = { $loader }의 새 버전이 나왔어요: { $version } (지금은 { $have } 버전이에요). 설치는 { $launcher }에서 해요. 업데이트는 인스턴스 설정에서 할 수 있어요. 꼭 업데이트할 필요는 없지만, 새 모드 중에는 이 새 버전이 필요한 것도 있어요.
scan-loader-new-server = { $loader }의 새 버전이 나왔어요: { $version } (서버는 { $have } 버전이에요). 서버를 만들 때 쓴 설치 프로그램으로 업데이트할 수 있어요. 꼭 업데이트할 필요는 없지만, 새 모드 중에는 이 새 버전이 필요한 것도 있어요.

scan-stray = ‘{ $folder }’ 폴더에 ‘{ $file }’ 파일이 있어요. 게임은 이런 파일을 읽지 못해요. 아마 필요 없는 파일이에요.
scan-nested = ‘{ $mods }’ 안의 ‘{ $folder }’ 폴더에 모드가 { $n }개 있어요. 게임은 ‘{ $mods }’ 안의 폴더에서는 모드를 불러오지 않아요.

scan-config-broken = ‘{ $name }’ 설정이 망가졌어요(파일 ‘{ $file }’, { $line }번째 줄). 이 때문에 게임이 시작되지 않을 수 있어요.

scan-config-broken-file = 설정 파일 ‘{ $file }’이(가) 망가졌어요({ $line }번째 줄). 이 때문에 게임이 시작되지 않을 수 있어요.

scan-twice = ‘{ $name }’ 모드가 두 개 설치돼 있어요. 게임은 하나만 쓰니까 오래된 쪽을 빼는 게 좋아요.

scan-not-a-mod = ‘{ $file }’ 파일은 모드 같지 않아요. 게임이 불러오지 않아요.

scan-not-a-mod-why = ‘{ $file }’ 파일은 모드 같지 않아요. 게임이 불러오지 않아요 ({ $why }).

scan-wrong-loader = ‘{ $name }’ 모드는 { $wants }용이에요. 선택한 게임의 { $have }에서는 작동하지 않아요.
# Multiple loaders and no reliable last launch.
scan-choose-game = 마지막으로 플레이한 버전을 알 수 없어요. 모드를 확인하려면 창 위쪽에서 게임 버전을 선택하세요.

scan-server-only = ‘{ $name }’ 모드는 서버 전용이에요. 보통 게임에서는 아무 일도 하지 않아요.
scan-client-only = ‘{ $name }’은(는) 클라이언트 전용 모드예요. 서버에는 필요 없고, 서버가 켜지지 않게 만들 수도 있어요.
scan-client-skipped = ‘{ $name }’은(는) 클라이언트 전용 모드예요. 서버가 불러오지 않아요. 방해되지는 않지만 여기에는 필요 없으니 빼도 돼요.

scan-dep-missing = ‘{ $name }’ 모드에는 다른 모드가 하나 더 필요해요: ‘{ $mod }’{ $count ->
        [0] {""}
       *[other] {" "}(버전 { $rule })
    }. 그런데 없어요.{ $search ->
        [failed] {" "}Modrinth에서 찾지 못했어요. 이름으로 직접 찾아 보세요.
        [unfit] {" "}Modrinth에 내 게임에 맞는 버전이 없어요.
       *[other] {""}
    }

scan-wrong-game = ‘{ $name }’ 모드는 다른 게임 버전용이에요 (필요한 버전: { $rule }, 내 버전: { $have }).

scan-dep-version = ‘{ $name }’ 모드에는 ‘{ $dep }’의 다른 버전이 필요해요. 필요한 버전: { $rule }, 지금 버전: { $have }.{ $installer ->
        [yes] {" "}‘{ $dep }’ 업데이트는 전용 설치 프로그램으로 해 주세요.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = ‘{ $name }’은(는) ‘{ $mod }’의 다른 버전에서만 작동해요. 필요한 버전은 { $rule }인데, 다른 모드에는 { $other }이(가) 맞아요. 함께 쓰면 실행되지 않아요.
scan-dep-optional = ‘{ $name }’ 모드는 ‘{ $dep }’의 모든 버전과 함께 쓸 수는 없어요. 맞는 버전: { $rule }, 지금 버전: { $have }. 이대로 둘 다 있으면 게임이 시작되지 않아요.

scan-rule-or = {" "}또는{" "}

scan-breaks = ‘{ $name }’ 모드와 ‘{ $other }’ 모드는 함께 쓸 수 없어요. 만든 사람이 그렇게 적었어요. 하나만 남겨 주세요.

scan-conflicts = ‘{ $name }’ 모드와 ‘{ $other }’ 모드는 함께 쓰면 문제가 생길 수 있어요. 만든 사람이 그렇게 적었어요.

scan-incompatible = ‘{ $name }’ 모드와 ‘{ $other }’ 모드는 함께 쓸 수 없어요 (Modrinth에 그렇게 적혀 있어요). 하나만 남겨 주세요.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] “{ $name }” { $version }이(가) “{ $other }” { $new } 버전에 없는 부분을 사용합니다.
   *[0] “{ $name }” { $version }이(가) “{ $other }” { $new } 버전에 없는 부분을 사용하므로 제대로 작동하지 않을 수 있습니다.
}

scan-unused-library = ‘{ $name }’ 모드는 다른 모드를 위한 라이브러리인데, 지금은 필요한 모드가 없어요. 빼도 돼요.

scan-bad-file = ‘{ $folder }’ 폴더에 ‘{ $file }’ 파일이 있어요: { $problem }.

scan-datapack-format = ‘{ $world }’ 세계의 ‘{ $name }’ 데이터 팩은 다른 게임 버전용이라 작동하지 않을 수 있어요 (형식 { $lo }–{ $hi }, 필요한 형식 { $want }).

scan-pack-format = { $state ->
        [on] 게임은 ‘{ $name }’ 리소스 팩을 다른 버전용으로 보기 때문에 시작할 때 꺼 버려요. 켜진 채로 둘 수 있지만 일부 그림이 이상하게 보일 수 있어요
       *[off] ‘{ $name }’ 리소스 팩은 다른 게임 버전용이라 일부 그림이 이상하게 보일 수 있어요
    }{ $told ->
        [no] {""}
       *[yes] {" "}(형식 { $lo }–{ $hi }, 필요한 형식 { $want })
    }.

scan-pack-missing = ‘{ $name }’ 리소스 팩이 게임에서 켜져 있는데 파일이 없어요. 게임이 시작할 때 목록에서 알아서 빼요.

scan-project-gone = ‘{ $name }’ 모드가 Modrinth에서 통째로 사라졌어요. 전에는 있었는데요. 모드에서 바이러스가 발견됐거나, 만든 사람이 그냥 지웠을 수 있어요. 이유를 알 때까지는 빼는 게 좋아요.

scan-version-gone = 내가 쓰는 ‘{ $name }’ 모드 버전이 Modrinth에서 내려갔어요. 보통은 오래된 버전을 내리지만, 가끔 바이러스가 있는 버전도 내려요. 다른 버전을 설치하는 게 좋아요.

scan-unknown-origin = ‘{ $name }’ 모드가 어디서 왔는지 몰라요. Modrinth에 이런 파일이 없어요. CurseForge나 GitHub나 만든 사람의 사이트에서 직접 받았나요? 그렇다면 괜찮아요. 기억이 안 나면 빼는 게 좋아요.

scan-world-lacking = { $place }에서 ‘{ $name }’ 모드로 플레이했는데, 지금은 { $state ->
        [off] 그 모드가 꺼져 있어요
       *[missing] 그 모드가 없어요
    }. 모드 없이 들어가면 거기에 있는 그 모드의 것들이 영영 사라져요.

scan-overlap = ‘{ $pack }’ 리소스 팩이 ‘{ $other }’ 리소스 팩의 그림 { $n }개를 덮어써요. 괜찮아요. 팩은 원래 그렇게 작동해요.

scan-keep-fits = 이 버전은 새 버전에도 맞아요

scan-keep-likely = 아마 그대로 실행돼요

scan-keep-unknown = Modrinth에 없어요. 만든 사람의 사이트에서 확인해 보세요
