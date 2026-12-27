# Texts of src/own_server/: "내 서버", a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client (클라이언트), its mods the client
# pack (클라이언트용 모드팩); a mod is client-only, server-only or needed on both.
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

own_server-title = 내 서버
own_server-about = 이 컴퓨터의 폴더에 있는 서버예요. Modivi가 서버의 모드와 클라이언트용 모드팩을 비교해서 동기화하도록 도와줘요.
own_server-empty = 서버 폴더를 Modivi에게 알려 주세요
    .text = [server.properties](term-properties), mods 폴더와 실행 파일이 있어요. Modivi는 결과를 modivi 폴더에 저장하며 서버를 시작하지 않아요.
own_server-add-first = 서버 폴더 고르기
own_server-add = 서버 추가
    .tip = 서버 폴더를 하나 더 고르기
own_server-forget = 목록에서 빼기
    .tip = 서버는 이 목록에서만 사라져요. 서버 폴더와 파일은 그대로 있어요.
own_server-pick = 서버가 어디에 있나요?
own_server-reading = 서버 폴더를 읽고 있어요…
own_server-checking = 서버의 모드를 확인하고 있어요…
own_server-gone = { $folder } 폴더에는 이제 서버가 없어요. 폴더를 옮겼거나 지웠어요.

own_server-is-game = 서버 폴더가 아니라 게임 폴더예요
    .text = { $folder }에는 클라이언트 파일이 들어 있어요. 서버라면 [server.properties](term-properties)가 있는 폴더를 고르세요.
own_server-as-game = 게임으로 열기
own_server-not-server = 여기에는 서버가 없어요
    .text = { $folder }에는 [server.properties](term-properties)도, 서버가 만드는 파일도 없어요. 서버를 켜는 폴더를 고르세요.
own_server-both = 여기에 게임과 서버가 같이 있어요
    .text = { $folder }에 클라이언트 파일과 서버 파일이 모두 있어요. 이 폴더를 서버로 열까요?
    .ok = 서버로 열기

own_server-on = 실행 중
own_server-off = 꺼져 있음
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = 모드 없는 Minecraft { $mc }
own_server-runs-unknown = { $engine } · 게임 버전을 알아내지 못했어요
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = 서버에 [모드 로더](term-loader)가 없어요. 모드는 폴더에 그대로 있지만 작동하지 않아요.
own_server-answers = 서버가 [{ $address }](term-address)에서 대답해요: 플레이어 { $max }명 중 { $online }명
    .note = 서버가 실행 중인 동안에는 Modivi가 서버 파일을 바꾸지 않아요. 보고 비교하는 것은 할 수 있어요.
own_server-held = 서버가 실행 중이에요. 파일을 쓰고 있어요
own_server-silent = [{ $address }](term-address)에서 아무도 대답하지 않아요. 서버가 꺼져 있어요
own_server-eula-none = 이 서버는 한 번도 켠 적이 없어요. 처음 켜면 eula.txt 파일을 만들고 바로 멈춰요. [EULA](term-eula)(Minecraft 사용권 계약)에 동의해 달라는 뜻이에요.
own_server-eula-false = eula.txt에 eula=true라고 적혀 있지 않으면 서버가 켜지지 않아요. 그렇게 적는 것이 [EULA](term-eula)에 동의하는 거예요. 내용을 읽어 보고, 동의한다면 직접 바꾸세요. Modivi는 대신 동의하지 않아요.
own_server-eula-read = EULA 읽기
own_server-eula-open = eula.txt 열기
    .tip = 파일이 글자 쓰는 프로그램에서 열려요. 거기서 false를 true로 바꾸고 저장하세요.
own_server-again = { common-check-again }
    .tip = 서버 폴더를 한 번 더 읽고, 서버가 실행 중인지 물어봐요
own_server-world = 세계 열기
    .tip = 이 서버의 세계 지도와 플레이어, 플레이어의 발전 과제를 볼 수 있어요. 여기서는 볼 수만 있어요. Modivi는 세계에서 아무것도 바꾸지 않아요.
own_server-folder = 폴더 열기
own_server-history = { history-title }
    .tip = 이 서버에서 Modivi가 바꾼 것이에요. 모든 변경은 되돌릴 수 있어요.
own_server-problems = 서버에 걸리는 것 ({ $n })

own_server-verdict-in = [클라이언트용 모드팩](term-client-pack)과 서버가 같아요. 이 모드팩이 있는 플레이어는 들어올 수 있어요
own_server-verdict-maybe = 모드는 같지만 모드 { $n }개는 버전이 달라요. 서버가 플레이어를 들여보내 주지 않을 수 있어요
own_server-verdict-out = 이 [클라이언트용 모드팩](term-client-pack)으로는 서버에 들어올 수 없어요
own_server-verdict-game = 서버의 게임 버전이나 [모드 로더](term-loader)가 달라요
own_server-count-not-on-server = 클라이언트용 모드팩의 모드 { $n }개가 서버에 없어요
own_server-count-not-mine = 서버에 있는 모드 { $n }개가 클라이언트용 모드팩에 없어요
own_server-count-other = 버전이 다른 모드가 { $n }개 있어요
own_server-mine = 클라이언트용 모드팩은 내 게임의 모드예요: { $game }
own_server-asking-modrinth = 어떤 모드가 [클라이언트 전용](term-client-mod)이고 어떤 모드가 [서버 전용](term-server-mod)인지 Modrinth에도 물어보고 있어요…
own_server-game-apart = 서버는 { $server }이고 클라이언트는 { $mine }이에요. 먼저 게임 버전과 [모드 로더](term-loader)가 같아야 해요. 다른 버전의 모드는 서버에서 돌아가지 않아요.
own_server-loader-where = Modivi는 서버의 로더를 바꾸지 않아요. { $engine } 사이트에 있는 서버용 설치 프로그램으로 설치해요.
own_server-loader-none = 서버에 [모드 로더](term-loader)가 없어요. 서버용 설치 프로그램으로 설치해요. 예를 들면 Fabric 사이트에 있어요. Modivi는 건드리지 않아요.
own_server-to-server = 서버에 동기화
    .tip = 클라이언트용 모드팩의 모드 중 서버에 필요한 것을 서버에 넣고, 버전이 다른 것은 바꾸고, 클라이언트 전용 모드는 빼요. 먼저 체크 표시가 있는 목록을 보여 줄게요.
    .ok = 동기화
    .note = 서버 폴더 ‘{ $name }’을(를) 바꿔요. 바꾸거나 뺀 것은 모두 사본에 담겨요. 이 서버의 ‘{ history-title }’에서 되돌릴 수 있어요.
own_server-to-game = 서버에서 가져오기
    .tip = 서버에는 있고 클라이언트에는 없는 모드와 그 새 버전을 클라이언트에 넣어요. 먼저 체크 표시가 있는 목록을 보여 줄게요.
    .ok = 가져오기
    .note = 서버 폴더 ‘{ $name }’에서 모드를 가져와서 내 게임에 넣어요. ‘{ history-title }’에서 되돌릴 수 있어요.
own_server-share = 클라이언트용 모드팩 공유하기
    .tip = 클라이언트용 모드팩을 파일, 사진, Wi-Fi로 플레이어에게 줘요. 서버와 같다면 그 모드팩으로 들어올 수 있어요.
own_server-nothing = 바꿀 것이 없어요. 이미 모두 같아요
own_server-running = 서버 ‘{ $name }’이(가) 실행 중이에요
    .ok = { own_server-again }
    .note = 서버가 실행 중인 동안에는 모드를 바꾸지 않아요. 서버가 모드를 붙잡고 있고, 새 모드는 다시 켜야 작동해요. 서버를 끄고 ‘{ own_server-again }’을 누르세요.

own_server-group-both = 클라이언트와 서버 모두 필요 ({ $n })
    .text = 이 모드는 [클라이언트](term-client)와 서버가 같은 버전이어야 해요. 아니면 서버가 들여보내 주지 않아요.
own_server-group-server = 서버 전용 모드 ({ $n })
    .text = [서버 전용 모드](term-server-mod)는 서버에서만 작동해요. 클라이언트에 없어도 괜찮아요.
own_server-group-game = 클라이언트 전용 모드 ({ $n })
    .text = [클라이언트 전용 모드](term-client-mod)는 게임 안에서만 작동해요. 서버에는 필요 없어요.
own_server-group-unknown = 환경 미지정 ({ $n })
    .text = Modrinth가 이 모드를 모르고, 모드 자신도 [환경](term-side)을 적어 두지 않았어요. 직접 정하세요.
own_server-group-notes = 알아 두면 되는 것 ({ $n })
own_server-row-other = { $name }: 클라이언트는 { $mine }, 서버는 { $theirs }
own_server-row-not-on-server = { $name } — 서버에 없어요
own_server-row-not-mine = { $name } — 클라이언트에 없어요
own_server-row-same = 같음 ({ $n }): { $names }
own_server-row-extra = { $name }은(는) 서버에 있는 [클라이언트 전용 모드](term-client-mod)예요. 서버가 켜지지 않을 수 있어요
own_server-row-skipped = { $name }은(는) 서버에 있는 [클라이언트 전용 모드](term-client-mod)예요. 서버가 불러오지 않으니 빼도 돼요
own_server-row-unsure-mine = { $name } — 클라이언트에는 있고 서버에는 없어요
own_server-row-unsure-theirs = { $name } — 서버에는 있고 클라이언트에는 없어요

own_server-group-put = 서버에 넣기
own_server-group-swap = 서버에 다른 버전이 있어요 — 클라이언트의 것을 넣기
own_server-group-extra = 클라이언트 전용 모드 — 서버에서 빼기
own_server-group-out = 서버에만 있는데 클라이언트에도 필요 — 서버에서 빼기
own_server-group-unsure = 환경 미지정 — 서버에 넣기
own_server-group-take = 클라이언트에 넣기
own_server-group-newer = 서버 쪽이 더 새로워요
own_server-group-unsure-game = 환경 미지정 — 클라이언트에 넣기
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
own_server-line-swap = { $name }: { $from }에서 { $to }(으)로{ $newer ->
        [theirs] {" "}(서버 쪽이 더 새로워요)
       *[no] {""}
    }
own_server-line-newer = { $name }: { $from }에서 { $to }(으)로
own_server-line-out = { $name }
own_server-kept = { $name } — 서버 전용 모드라서 그대로 둬요

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = 플러그인 ({ $n })
own_server-plugins-none = plugins 폴더가 아직 비어 있어요.
own_server-plugins-update-all = 모두 업데이트 ({ $n })
    .tip = 이 서버에 맞는 Modrinth의 새 버전이에요. 먼저 무엇이 새로워졌는지 보여 드려요.
# The tip of a plugin's switch.
own_server-plugin-is-on = 플러그인이 켜져 있어요. 꺼진 플러그인은 폴더에 남아 있고, 서버가 불러오지만 않아요.
own_server-plugin-is-off = 플러그인이 꺼져 있어요. 켜면 서버가 다음에 시작할 때 불러와요.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = Paper 전용
own_server-plugin-not-on-modrinth = Modrinth에 없음
own_server-plugin-settings = 설정
# $version: the new version.
own_server-plugin-update = { $version } 버전으로 업데이트
own_server-settings = 서버 설정
    .tip = 서버 속성(server.properties)과 서버의 다른 설정 파일도 모드 설정과 같은 창에서 열어요
    .mods = 서버 속성(server.properties)과 서버 모드의 config 폴더 설정을 게임 모드 설정과 같은 창에서 열어요
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = 플러그인이 아니에요
own_server-plugin-is-mod = 모드예요. Paper와 Spigot은 모드를 실행하지 않아요
own_server-plugin-broken = plugin.yml을 읽을 수 없어요
# $file: the file; $why: one of the three above.
own_server-plugin-bad = plugins 폴더에 ‘{ $file }’ 파일이 들어 있어요: { $why }. 아마 필요 없는 파일이에요.
own_server-plugin-twice = ‘{ $name }’ 플러그인이 두 개 있어요. 서버는 하나만 불러오니 오래된 쪽을 빼는 게 좋아요.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = ‘{ $name }’ 플러그인에는 ‘{ $dep }’ 플러그인이 필요한데, 없어요. 그게 없으면 이 플러그인은 시작되지 않아요.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = ‘{ $name }’ 플러그인은 Minecraft { $api } 이상용인데, 서버는 { $mc } 버전이에요. 서버가 불러오지 못해요.
own_server-plugin-paper-only = ‘{ $name }’ 플러그인은 Paper에서만 작동하는데, 이 서버는 Spigot이에요.
