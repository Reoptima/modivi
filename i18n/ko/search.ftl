# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = 검색
    .tip = 무엇이든 찾아요: 페이지, 모드, 모드 설정 ({ $keys })
search-hint = 무엇을 찾을까요? 페이지, 모드, 설정
search-start = 예: ‘느려요’, ‘Sodium’, ‘안개’, ‘되돌리기’.
search-nothing = 찾지 못했어요. 다른 단어로 해 보거나 Modrinth에서 찾아보세요.
search-reading = 모드 설정을 읽고 있어요…
search-layout = 다른 키보드 배열이 켜져 있었던 것 같아요. ‘{ $query }’(으)로 찾을게요.
search-group-places = 페이지와 할 일
search-group-items = 설치된 것
search-more = { $n }개 더 보기
search-modrinth = Modrinth에서 ‘{ $query }’ 찾기
    .sub = 내 게임에 맞는 새 모드
search-keys-pick = 고르기
search-keys-open = 열기
search-keys-close = 닫기
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] 리소스 팩
    [shader] 셰이더
    [datapack] 데이터 팩
    [plugin] 플러그인
    [library] 라이브러리
   *[mod] 모드
}
search-off = 꺼짐
search-on-value = 켜짐
search-off-value = 꺼짐

## Where each place is in the window: under its name

search-spot-menu = 메뉴
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = 내 게임: 플레이할 수 있나요
    .words = 홈 처음 확인 문제 오류 모두 고치기 준비 세계 플레이할 수 있나
search-go-mods = 내 모드
    .words = 모드팩 목록 설치된 켜기 끄기 빼기 삭제 라이브러리 도우미
search-go-updates = 업데이트
    .words = 모두 업데이트 새 버전 오래된 { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = 꺼진 모드
    .words = 비활성 껐어요 안 돼요
search-go-packs = { pages-tab-packs }
    .words = 리소스팩 텍스처 텍스처팩 그림 소리
search-go-shaders = { pages-tab-shaders }
    .words = 쉐이더 그림자 빛 그래픽 예쁘게 Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = 데이터팩 세계
search-go-catalog = { main-nav-catalog }
    .words = 새 모드 카탈로그 다운로드 설치 추가 Modrinth 리소스 팩 셰이더
search-go-crashes = { main-nav-crashes }
    .words = 튕겨요 크래시 꺼져요 안 켜져요 실행 안 됨 오류 고장
search-go-more = { main-nav-more }
    .words = 기타 나머지 메뉴
search-go-upgrade = { pages-tab-upgrade }
    .words = 게임 업데이트 버전 바꾸기 Minecraft 마인크래프트
search-go-speed = { speed-title }
    .words = 렉 버벅임 끊김 느림 느려요 fps 프레임 빠르게 최적화 렌더 거리 시야 거리 Sodium Lithium 메모리 램 RAM
search-go-keys = { keys-title }
    .words = 조작 키 설정 단축키 버튼 충돌 같은 키 두 가지 동작 다시 지정
search-go-server = { more-server }
    .words = 서버 멀티플레이 들어가기 접속 들어갈 수 있나 서버 모드
search-go-own-server = { own_server-title }
    .words = 내 서버 자기 서버 서버 폴더 server.properties eula 서버 모드 동기화 똑같이 만들기 Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = 주기 보내기 저장 파일 mrpack 그림 Wi-Fi 와이파이 내보내기 모드 목록
search-go-take = 다른 사람 모드팩 받기
    .words = 받기 가져오기 열기 파일 mrpack 그림 Wi-Fi 와이파이 친구
search-go-world = { world_share-title }
    .words = 세계 공유 월드 보내기 세계 저장 맵 친구
search-go-history = { history-title }
    .words = 변경 기록 되돌리기 취소 원래대로 백업 무엇이 바뀌었나 기록
search-go-cleaning = { space-title }
    .words = 디스크 공간 비우기 청소 오래된 것 삭제 백업 로그 보고서 캐시
search-go-access = { access-title }
    .words = 접근성 큰 글자 글꼴 작아요 잘 안 보여요 대비 고대비 내레이터 화면 읽기 프로그램 스크린 리더 NVDA 애니메이션 움직임 알림 메시지
search-go-settings = Modivi 설정
    .words = 옵션 프로그램 베타 버전
search-go-memory = { setup-memory-title }
    .words = 램 RAM 기가바이트 메모리 부족 할당
search-go-language = 창 언어
    .words = 언어 번역 한국어 영어 language
search-go-update = Modivi 버전과 업데이트
    .words = Modivi 업데이트 업데이트 확인 버전 번호 베타 새 버전
search-go-playful = { setup-playful }
    .words = 애니메이션 움직임 재미 생동감 튀는 불꽃 체크 애니메이션 끄기
search-go-festive = { setup-festive }
    .words = 겨울 눈 새해 연말 크리스마스 장식 눈 없애기 끄기
search-go-card = { setup-card-title }
    .words = 그래픽 카드 그래픽카드 gpu nvidia geforce rtx intel amd radeon 3d 부드럽게 배터리
search-go-parts = { setup-parts }
    .words = 다운로드 느림 멈춤 끊김 안 받아짐 나눠서
search-go-folder = { more-folder }
    .words = 폴더 열기 .minecraft 탐색기 파일
search-go-tune = { settings-all-title }
    .words = 컨피그 config 모드 옵션 셰이더 설정
search-go-tour = { setup-tour-title }
    .words = 도움말 사용법 팁 튜토리얼 어디
search-go-play = 플레이
    .words = 게임 시작 실행 런처 시작하기
search-go-check = 다시 확인
    .words = 다시 검사 새로 고침 모드 확인
search-go-quiz = { quiz-title }
    .words = 설문 고르기 무엇을 설치 모드로 플레이 시작 시작 세트 Fabric NeoForge 로더 친구용 모드 셰이더 지도
search-go-tips = { tour-tips }
    .words = 팁 도움말 안내 튜토리얼 그룹 더 보기 월드 지도
search-go-news = { tour-news }
    .words = 새 소식 새로운 기능 글 기능 사진 버전 정보
search-go-support = { support-title }
    .words = 후원 도움 별 스타 github 깃허브 링크 알리기 기부 도네이션 ko-fi kofi patreon 패트리온 아이디어 제안 의견
search-go-game = 게임 고르기
    .words = 게임 버전 설치 설정 런처 Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = AI 인공지능 claude chatgpt codex mcp 연결
search-go-wait = { setup-wait-title }
    .words = 기다리기 대기 초 타이머 카운트다운 지우기 바로 버튼 기다리지 않기

search-at-tip = @와 모드 이름을 쓰면 그 모드 안에서만 찾아요.
search-no-mod = 설치된 모드 중에 ‘{ $name }’은(는) 없어요.
search-mod-nothing = 이 모드에서는 아무것도 찾지 못했어요. 다른 단어로 해 보세요.
