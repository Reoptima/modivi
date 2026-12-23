# src/launcher/quiz.rs와 quiz_view.rs의 텍스트. 설명은 러시아어 파일에 있어요.

quiz-title = 모드 고르기
quiz-about = 질문 몇 개에 답하면 Modivi가 플레이 방식에 맞는 모드를 골라 줘요. 아직 없는 것만 설치해요.
quiz-step = { $n }/2단계: { $name }
quiz-step-loader = 로더
quiz-step-wishes = 게임에서 원하는 것
quiz-next = 다음

quiz-loader-question = 어떤 모드 로더를 설치할까요?
quiz-loader-about = 로더는 모드를 실행하는 프로그램이에요. 모드는 저마다 자기 로더용으로 만들어지기 때문에, 고른 로더에 따라 설치할 수 있는 모드가 달라져요.
quiz-mod-first = ‘{ $name }’에는 모드 로더가 필요한데, 이 게임에는 아직 없어요. 여기서 로더를 먼저 설치한 다음 ‘{ main-nav-catalog }’에서 모드를 설치해 주세요.
quiz-recommended = 추천
quiz-count = Modrinth의 Minecraft { $mc }용 모드: { $count }개.
quiz-count-most = Modrinth에서 Minecraft { $mc }용 모드가 가장 많아요: { $count }개.
quiz-site = { $site } 사이트
quiz-fabric-first = 게임 새 버전에는 보통 가장 먼저 나와요. 출시 당일이나 그보다 먼저요.
quiz-fabric-modivi = Modivi가 Fabric API와 함께 알아서 설치하고, 똑같이 제거해요. ‘{ history-title }’에 기록 하나로 남아요.
quiz-fabric-guide = 설치 방법과 모드 찾는 곳
quiz-neoforge-old = NeoForge용 모드가 가장 많은 버전은 Minecraft 1.21.1이에요: { $count }개.
quiz-neoforge-big = 기술과 마법을 다루는 큰 모드 상당수가 NeoForge와 Forge용으로 만들어졌어요. Create, Mekanism, Applied Energistics 2 같은 모드요. 게임 새 버전용은 보통 더 늦게 나와요.
quiz-neoforge-how = NeoForge 사이트의 전용 설치 프로그램으로 설치해요. 설치되면 Modivi가 알아채고 이 질문으로 돌아와요.
quiz-quilt = Fabric에서 갈라져 나온 로더예요. Fabric 모드 대부분을 실행할 수 있고, 모드는 여기서 Fabric API를 가져다 써요. 로더는 2022년부터 베타이고, Quilt는 자체 라이브러리 QSL을 2025년 12월에 끝냈어요. Modivi가 알아서 설치해요.
quiz-forge = 2023년에 NeoForge가 갈라져 나온 로더예요. 주로 오래된 모드팩에 필요해요. 사이트의 전용 설치 프로그램으로 설치해요.
quiz-forge-old = Forge용 모드가 가장 많은 버전은 Minecraft 1.20.1이에요: { $count }개.
quiz-more-loaders = 로더 두 개 더: Quilt와 Forge
quiz-no-numbers = 지금은 로더마다 모드가 몇 개인지 알 수 없어요. Modrinth가 응답하지 않았어요.
quiz-loader-bar = 로더: { $loader }

quiz-with = 다른 사람과 같이 플레이하나요?
    .hint = 싱글플레이로만 한다면 아무것도 고르지 마세요.
quiz-host = 친구를 위한 내 세계
    .text = 게임의 ‘LAN 서버 열기’ 버튼이에요. 친구들이 가까운 Wi-Fi나 인터넷으로 들어와요.
quiz-server = 서버에서
    .text = ‘멀티플레이’의 서버예요. 어떤 모드는 서버에도 있어야만 작동해요.
quiz-what = 무엇을 더할까요?
    .hint = 여러 개 고를 수 있어요.
quiz-faster = 더 빠르게
    .text = 프레임이 늘고 게임이 부드러워져요.
quiz-prettier = 더 예쁘게
    .text = 셰이더: 빛, 그림자, 물, 하늘.
quiz-handier = 더 편하게
    .text = 지도, 레시피, 도움말, 인벤토리.
quiz-new = 게임에 새로운 것
    .text = 몹, 블록, 모험. 세계가 이 모드들에 기대게 돼요.

quiz-list = 설치할 것
quiz-group = { $wish }: { $all }개 중 { $n }개 — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $all }개 중 { $n }개
quiz-group-none = { $wish }: 설치할 것 없음
quiz-looking = Minecraft { $mc }용으로 무엇이 나왔는지 보고 있어요…
quiz-looking-new = 맞는 게임 버전과 그 버전용으로 무엇이 나왔는지 보고 있어요…
quiz-other-game = Minecraft { $shown }에는 Fabric API까지 갖춘 { $loader } 버전이 없어서, Minecraft { $mc }용으로 설치할게요.
quiz-failed = Modrinth에 물어보지 못했어요: { $error }
quiz-is-off = 이미 있지만 꺼져 있어요. 켤게요
quiz-taken = 이미 있어요: { $name }
quiz-refused = ‘{ $name }’과(와) 함께 쓸 수 없어요
quiz-not-out = 아직 { $mc }용이 없어요
quiz-unasked = Modrinth에서 알아내지 못했어요
quiz-needs-shaders = Iris가 필요해요. 없으면 셰이더가 보이지 않아요
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = ‘{ $name }’란: 설명과 그림
quiz-none-out = 이 세트의 모드는 아직 { $loader } { $mc }용으로 나오지 않았어요.
quiz-speed-page = 그 밖에 할 수 있는 것: ‘{ speed-title }’
quiz-already = 이미 있어요: { $names }
quiz-who-host = 나만
    .tip = 친구들은 설치하지 않아도 돼요. 이 모드 없이 들어올 수 있어요.
quiz-who-all = 모두 필요
    .tip = 같이 플레이하는 모두와 서버에 있어야만 작동해요.
quiz-server-about = 속도, 지도, 레시피 모드는 어느 서버에서나 쓸 수 있어요. 새 블록을 더하는 모드는 서버와 같은 것이 있어야 해요. 서버 확인에서 알려 줘요.
quiz-new-about = 이런 모드는 수천 개라서 직접 고르는 게 좋아요. ‘{ main-nav-catalog }’에 ‘{ ui-category-adventure }’, ‘{ ui-category-mobs }’, ‘{ ui-category-worldgen }’, ‘{ ui-category-decoration }’ 분류가 있어요.
quiz-new-find = ‘{ main-nav-catalog }’ 열기
quiz-api = 그리고 Fabric API. 거의 모든 Fabric 모드에 필요한 기본 모드예요.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = 기본
quiz-api-row = 거의 모든 Fabric 모드에 필요해요. 없으면 많은 모드가 실행되지 않아요.
quiz-nothing-asked = 게임에서 원하는 것을 골라 주세요.

quiz-mod-iris = 셰이더를 보여 주고 Sodium과 함께 작동해요.
quiz-mod-oculus = Forge 게임에서 셰이더를 보여 줘요.
quiz-mod-complementary = 셰이더: 부드러운 빛, 그림자, 물, 구름. 바로 켜져요. 끄려면 ‘{ pages-tab-shaders }’ 목록에서 끄면 돼요.
quiz-mod-lights = 손에 든 횃불로도 주변이 밝아져요.
quiz-mod-minimap = 화면 구석의 작은 지도.
quiz-mod-worldmap = 지금까지 탐험한 곳 전체의 큰 지도.
quiz-mod-jei = 모든 아이템의 레시피: 무엇으로 무엇을 만드는지.
quiz-mod-jade = 화면 위쪽 도움말: 앞에 있는 블록이나 생물이 무엇인지.
quiz-mod-appleskin = 음식이 배를 얼마나 채우는지 보여 줘요.
quiz-mod-mousetweaks = 마우스와 휠로 인벤토리의 아이템을 더 빨리 옮겨요.
quiz-mod-zoomify = 망원경처럼 확대해요. 키 하나로요.
quiz-mod-e4mc = 내 세계에 주소를 만들어 친구들이 인터넷으로 들어오게 해요. 공유기 설정은 필요 없어요. 연결은 모드 제작자의 서버를 거쳐요.
quiz-mod-voice = 내 세계에서 플레이하는 사람들과 음성으로 대화해요. 가까운 Wi-Fi로 LAN에 연 세계에서 작동해요. e4mc로는 음성이 가지 않아요. 저절로 선택되지 않아요. 음성으로 말하고 싶으면 선택하세요.
quiz-server-jei = 서버에서는 JEI가 서버에도 있어야만 레시피가 보여요.
quiz-server-minimap = 어떤 서버는 지도에 다른 플레이어와 몹을 보여 주는 것을 허락하지 않아요.

quiz-bar-first = 먼저 { $loader }을(를) 설치하세요
quiz-by-hand = { $loader } 사이트에서 설치 프로그램을 내려받아 열고 { common-install-client }를 고른 다음 확인하세요. 설치 프로그램은 .jar 파일이에요. 열리지 않으면 컴퓨터에 Java가 없는 거라서, 그럴 땐 Fabric을 고르는 게 더 쉬워요. 로더가 설치되면 Modivi가 알아채고 이 목록을 열어요.
quiz-pick-fabric = Fabric 고르기

quiz-bar = { $loader }와 Minecraft { $mc }용 모드 { $n }개
quiz-install = 모드 { $n }개 설치
    .tip = 모두 ‘{ history-title }’에 기록 하나로 들어가고, 똑같이 되돌릴 수 있어요.
quiz-bar-none = 고른 것은 모두 이미 있어요
quiz-see-list = 목록 보기

quiz-after = 설치한 다음
    .catalog = 모드 더 찾기
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = 이 세트의 모드들은 새 블록이나 아이템을 더하지 않아서, 세계가 이 모드들에 기대지 않아요. 어떤 것이든 나중에 끌 수 있어요. 마음에 들지 않는 게 있으면 ‘{ history-title }’에서 모두 되돌릴 수 있어요.
quiz-ask-check = 이 모드들을 설치하면 게임이 시작되지 않을 수 있어요

quiz-other-no-loader = 이 인스턴스에는 모드 로더가 없어요. 로더는 { $launcher }이(가) 설치해요. 이 인스턴스의 설정에서, 또는 Fabric으로 새 인스턴스를 만들어서요. 로더가 생기면 여기로 돌아오세요. Modivi가 모드를 골라 줄게요.
quiz-has-loader = 로더: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = 로더는 { $launcher }의 인스턴스 설정에서 바꿔요.

quiz-offer = 모드를 더 고를까요?
    .text = 질문 몇 개에 답하면 Modivi가 속도, 모습, 편의, 친구와 플레이를 위한 모드를 추천해요. 아직 없는 것만 설치해요.
    .later = 나중에
    .never = 다시 묻지 않기

quiz-ask-new = 모드로 플레이를 시작할까요?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = 모드 { $n }개를 설치할까요?
quiz-ok = 설치
quiz-ask-what = Modivi가 Minecraft { $mc }용 { $loader } { $version }을 설치하고 런처에 설치 설정 ‘{ $name }’을 추가해요. 런처가 알아서 그 설정을 골라요.
quiz-ask-download = 게임 { $mc } 자체는 런처에서 ‘{ starter-play }’를 누를 때 런처가 내려받아요. 그래서 처음 실행은 평소보다 오래 걸려요.
quiz-ask-close = 그 전에 Minecraft 런처를 닫아 주세요. 열려 있는 런처는 새 설치 설정을 보지 못해요.
quiz-ask-open = Minecraft 런처가 지금 열려 있어요. 닫은 다음 ‘{ quiz-ok }’를 눌러 주세요.
quiz-mod-menu = 게임 메뉴에 모든 모드와 설정을 볼 수 있는 ‘모드’ 버튼이 생겨요.
