versions-title = ‘{ $name }’ 버전

versions-hint = 버전을 누르면 무엇이 새로운지 볼 수 있어요. 새 버전에 문제가 있으면 이전 버전으로 돌아갈 수 있어요.
    .new = 버전을 누르면 무엇이 새로운지 볼 수 있어요. ‘추천’은 ‘{ catalog-install }’ 버튼이 설치하는 버전이에요.

versions-changes = { $version } 변경 사항
versions-author = 제작자의 변경 기록
versions-pending = 교체하기 전에 Modivi가 파일과 켜진 모드를 확인해요.
versions-choose = { $version } 선택…
versions-loading = 어떤 버전이 있는지 알아보는 중…

versions-failed = 안 됐어요: { $error }

versions-none = Modrinth에 내 게임에 맞는 버전이 없어요.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = 검사에서 문제가 없어도 이전 버전에서는 일부 모드가 작동하지 않을 수 있어요.
versions-unknown-file = Modrinth에서 ‘{ $name }’ 모드를 확인하지 못해 모드를 교체할 수 없어요.
versions-unchecked = 호환성을 확인할 수 없어요. Modrinth 연결, 게임 버전, 모드 종류와 업데이트 채널을 확인하세요. 파일은 교체하지 않았어요.
versions-changed = 게임이나 파일이 변경되었어요. 다시 검사한 후 버전을 선택하세요.
versions-requires = { $what ->
        [version] ‘{ $name }’에는 모드 ‘{ $mod }’의 { $version } 버전이 필요해요.
        [other] ‘{ $name }’에는 모드 ‘{ $mod }’의 특정 버전이 필요해요. 어떤 버전인지는 알아내지 못했어요.
        [mod] ‘{ $name }’에는 모드 ‘{ $mod }’이(가) 필요한데, 켜진 모드 중에 없어요.
       *[nothing] ‘{ $name }’에는 Modrinth의 다른 모드가 하나 더 필요해요. 이름은 알아내지 못했어요.
    }

versions-newer = 내 것보다 새 버전 · { $n }

versions-now = 지금 설치됨

versions-older = 옛 버전

versions-beta = 베타
    .tip = 시험 버전이에요. 제작자가 아직 확인하는 중이라 문제가 있을 수 있어요.

versions-alpha = 알파
    .tip = 초기 시험 버전이에요. 제작자가 이제 막 확인하기 시작해서 문제가 자주 있을 수 있어요.

versions-row = { $version }{ $tag }, { $date }

versions-brings = { $version }(으)로 업데이트하면 새로 생기는 것

versions-takes = { $version }(으)로 돌아가면 없어지는 것

versions-own = { $version }에서 새로워진 것

versions-is-now = 지금 이 버전이 설치되어 있어요

versions-update = { $version }(으)로 업데이트

versions-back = { $version } 버전으로 돌아가기…
    .tip = 지금 설치된 버전은 백업으로 가요. ‘{ history-title }’에서 되돌릴 수 있어요.

versions-pin = 고정해서 ‘{ pages-update-all }’가 건드리지 않게 하기

versions-all = 내 게임용

versions-variants = { $n }가지

versions-advised = 추천

versions-variant = 종류
    .pick = 이 버전은 파일이 여러 개예요. 설치할 것을 골라 주세요. 어떤 것이 필요한지는 Modivi가 알 수 없어요.
    .switch = ‘{ $variant }’ 종류 설치

versions-install = 이 버전 설치

versions-hold = 저절로 업데이트하지 않기
    .tip = { care-pin-tip } { care-pin-update-tip }
