common-quote = ‘{ $text }’

common-list-sep = {", "}

common-close = 닫기

common-cancel = 취소

common-back = 뒤로

common-stop = 멈추기
common-pause = 일시 정지

common-beta = 베타
    .text = 새로 생긴 메뉴예요. 사용할 수 있지만 아직 바뀌는 중이라 오류가 있을 수 있어요.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = 정렬
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = 자세히

common-memory-unknown = 컴퓨터 메모리가 얼마인지 알아내지 못했어요.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] ‘클라이언트 설치’(‘Install client’)
       *[other] ‘Install client’
    }
common-install-server = { $loader ->
        [NeoForge] ‘서버 설치’(‘Install server’)
       *[other] ‘Install server’
    }

common-group-off = 있지만 꺼져 있어요 — 켜기

common-close-game-first = 먼저 게임을 닫아 주세요. 게임은 닫힐 때 자기 설정을 다시 써요.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = 컴퓨터와 같게
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = { $from }에서 { $to }(으)로

common-bulk-all = 모두 선택

common-bulk-picked = 선택: { $n }개

common-bulk-clear = 선택 해제

# Undo or delete a backup that is no longer there.
common-backup-missing = 이 백업을 사용할 수 없어요. 삭제되었거나 이미 변경을 되돌렸을 수 있어요.

# Gallery and mod screenshots.
common-picture = 사진 { $total }장 중 { $n }번째

# Shared action on two pages.
common-delete-forever = 완전히 지우기

# Shared action on two pages.
common-check-again = 다시 확인
