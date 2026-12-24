ui-tag-beta = {" "}(베타)

ui-tag-alpha = {" "}(알파)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } 외 { $rest }개
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, 업데이트: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = { $n }초 뒤에 누를 수 있어요
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = { $n }초만 더 기다려요. 버튼의 줄이 다 차면 누를 수 있어요.
ui-waiting = 잠깐만요
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = Alt + 왼쪽 화살표 키나 마우스 옆의 ‘뒤로’ 버튼으로도 돌아갈 수 있어요.

ui-failed-start = 안 됐어요

ui-category-adventure = 모험

ui-category-cursed = 특이한 것

ui-category-decoration = 장식

ui-category-economy = 경제

ui-category-equipment = 장비

ui-category-food = 음식

ui-category-game-mechanics = 게임 규칙

ui-category-library = 라이브러리

ui-category-magic = 마법

ui-category-management = 관리

ui-category-minigame = 미니게임

ui-category-mobs = 몹

ui-category-optimization = 최적화

ui-category-social = 소통

ui-category-storage = 보관

ui-category-technology = 기술

ui-category-transportation = 이동

ui-category-utility = 편의 기능

ui-category-worldgen = 세계 생성

ui-sides-both-optional = 게임에서 필요해요. 서버는 있어도 되고 없어도 돼요

ui-sides-both = 게임과 서버 모두 필요해요

ui-sides-client = 게임에서만 필요해요: [클라이언트 전용 모드](term-client-mod)

ui-sides-server = 서버에서만 필요해요: [서버 전용 모드](term-server-mod)

ui-sides-client-plain = 게임에서만 필요해요

ui-sides-server-plain = 서버에서만 필요해요

ui-count-millions = { $whole }.{ $tenth }M

ui-count-thousands = { $n }K
ui-thousands = {","}

ui-size-gb = { $whole }.{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $month }월 { $day }일

ui-ago-now = 방금

ui-ago-minutes = { $n }분 전

ui-ago-hours = { $n }시간 전

ui-ago-days = { $n }일 전

ui-files = 파일 { $n }개

ui-size-mb-tenths = { $whole }.{ $tenth } MB
ui-retry = 다시 시도
ui-details = 자세히
ui-copy = 복사

ui-wait-skip = 더 기다리지 않기
    .tip = 버튼을 바로 누를 수 있어요. 질문은 그대로 나와요. 기다리기는 ‘{ setup-title }’에서 다시 켤 수 있어요.
