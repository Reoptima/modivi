# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = 접근성
access-about = Modivi가 글자, 색, 움직임을 어떻게 보여 줄지 정해요. ‘{ common-as-system }’는 컴퓨터 설정을 따라요.

## The choices of a part ({ common-as-system } comes first)
access-on = 켜기
access-off = 끄기
# «Меньше движения»: always less motion, or never.
access-always = 항상
access-never = 안 함

## The parts of the section
access-contrast = 고대비 모드
    .text = 선명한 색으로 글자, 테두리, 아이콘이 더 잘 보여요.
# Under a part's choices, when the system has it on now.
access-contrast-system = 지금 시스템에서 고대비가 켜져 있어요.
access-text = 글자 크기
    .text = 창 안의 모든 것이 커져요: 글자, 버튼, 아이콘.
    .keys = 키로도 바꿀 수 있어요: { $key } 키와 더하기나 빼기, { $key } 키와 0은 시스템 크기로.
# $n: the system's text size in per cent.
access-text-system = 시스템 글자가 보통보다 커요: { $n }%.
access-calm = 움직임 줄이기
    .text = 창과 목록이 부드럽게 움직이지 않고 바로 나타나요.
access-calm-system = 지금 시스템에서 애니메이션 효과가 꺼져 있어요.
access-calm-playful = ‘{ setup-title }’의 재미있는 애니메이션도 꺼요.
access-messages = 메시지
    .text = 창 아래쪽에 한 일을 알려 주는 메시지와 ‘{ windows-undo }’ 버튼이 나와요.
access-stay = 메시지가 저절로 사라지지 않게 하기
    .tip = ‘{ windows-toast-hide }’ 버튼을 누를 때까지 메시지가 남아요.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = 시스템 알림만큼 보여 주기: { $n }초
access-reader = 화면 읽기 프로그램
access-reader-windows = Modivi는 화면 읽기 프로그램과 함께 쓸 수 있어요: NVDA, JAWS, 내레이터.
access-reader-mac = Modivi는 화면 읽기 프로그램 VoiceOver와 함께 쓸 수 있어요.
access-reader-linux = Modivi는 화면 읽기 프로그램 Orca와 함께 쓸 수 있어요.
access-reader-on = 지금 화면 읽기 프로그램이 실행 중이에요.

## The welcome, shown once when the system has something of it on
access-welcome-lead = 시스템에서 켜져 있는 것:
# The tick under each thing the system has on.
access-welcome-use = Modivi에서도 쓰기
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Modivi에서도 쓰기: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = 알림을 더 오래 표시: { $n }초
    .text = Modivi 메시지도 더 오래 보여요.
access-welcome-reader = 화면 읽기 프로그램이 실행 중이에요
access-welcome-later = 나중에도 모두 바꿀 수 있어요: ‘{ main-nav-more }’ → ‘{ access-title }’
access-welcome-go = 계속
