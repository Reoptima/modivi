server-title = 서버 확인

server-about = 게임의 서버 목록(‘멀티플레이’)에 있는 서버와 주소를 입력한 서버에, 게임이 묻는 것과 똑같이 물어봐요. 이 창이 열려 있는 동안에만요.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = 서버 주소
    .hint = 서버 주소: play.example.org 또는 192.168.1.5
    .check = 확인

server-empty = 게임에 아직 서버가 없어요.

server-empty-how = 위에 주소를 입력하거나 게임 안에서 서버를 추가하세요: ‘멀티플레이’를 누르고 ‘서버 추가’를 누르면 돼요. 그다음 여기서 ‘{ common-check-again }’을 누르세요.

server-asking = 서버에 물어보는 중…

server-again = { common-check-again }
    .tip = 모든 서버에 다시 물어봐요. 서버 목록도 새로 읽어요.

server-verdict-in = 들어갈 수 있어요

server-verdict-version = 버전이 맞아요

server-verdict-maybe = 못 들어갈 수도 있어요

server-verdict-out = 못 들어가요

server-verdict-gone = 응답이 없어요

server-no-name = 그런 주소는 없어요. 게임에 제대로 적혀 있는지 확인하세요.

server-closed = 서버가 응답하지 않아요. 꺼져 있거나, 주소나 [포트](term-port)가 달라요.

server-silent = 이 주소에 무언가 있지만, Minecraft 서버처럼 응답하지 않아요.

server-same-game = 게임 버전이 같아요: { $version }.
    .named = 게임 버전이 같아요: { $version } ({ $server }).

server-other-game = 서버는 { $theirs } 버전이고, 내 게임은 { $mine }이에요. 게임이 ‘호환되지 않는 버전이에요!’라고 할 거예요. 서버와 같은 버전이 필요해요.
    .unnamed = 서버는 다른 버전이고, 내 게임은 { $mine }이에요. 게임이 ‘호환되지 않는 버전이에요!’라고 할 거예요. 서버와 같은 버전이 필요해요.

server-players = 플레이 중: { $online } / { $max }.
    .only = 플레이 중: { $online }.
    .hidden = 몇 명이 플레이 중인지 서버가 알려 주지 않아요.

server-players-names = 플레이 중: { $online } / { $max } — { $names }.
    .only = 플레이 중: { $online } — { $names }.

server-full = 서버가 꽉 찼어요. 누가 나가면 들어갈 수 있어요.

server-other-loader = 서버에는 { $theirs }용 모드가 있고, 내 게임은 { $mine }이에요. 이런 모드로는 들어갈 수 없어요.

server-mods-none = 서버에는 게임 쪽에서도 필요한 모드가 없어요.

server-mods-same = 서버의 모드가 같은 버전으로 다 있어요({ $n }).

server-mods-missing = 서버에는 있는데 나한테는 없는 모드가 있어요({ $n }): { $names }.

server-get = 없는 것 설치하기({ $n })
    .tip = 이 모드들을 Modrinth에서 서버와 같은 버전으로 찾고, 무엇을 설치할지 물어볼게요.

server-get-looking = Modrinth에서 찾는 중…
server-refused = 지난번에 서버가 들여보내 주지 않았어요: 모드 { $n }개가 없었어요
server-refused-get = 설치
    .tip = 이 모드들을 Modrinth에서 내 게임용으로 찾고, 무엇을 설치할지 물어봐요

server-mod-other = { $name }: 서버는 { $theirs }, 나는 { $ours }.

server-mod-versions = 다른 버전
    .tip = 이 모드의 모든 버전이에요. 서버와 같은 버전을 설치할 수 있어요.

server-mods-cut = 서버가 모드 목록을 다 보내지 않았어요. 너무 길어서요. 받은 것만 확인했어요.

server-neoforge = 서버가 NeoForge예요. 어떤 모드가 있는지 미리 알려 주지 않아요. 게임 버전만 확인했어요. 모드 목록은 보통 서버 사이트에 있거나 서버 주인이 알고 있어요.

server-no-mods = 서버가 어떤 모드가 있는지 알려 주지 않아요. 일반 서버와 Fabric 서버가 그래요. 게임 버전만 확인했어요. 모드 목록은 보통 서버 사이트에 있거나 서버 주인이 알고 있어요.

server-ms = 응답: { $ms } ms

server-get-title = ‘{ $server }’ 서버에 맞는 모드를 설치할까요?
    .ok = 설치

server-get-note = 모드는 Modrinth에서만 받고, 파일을 하나하나 확인해요.

server-group-same = 없는 것 — 서버와 같은 버전을 Modrinth에서 다운로드

server-group-near = Modrinth에 그 버전이 없어요 — 다른 버전을 설치할까요? 그러면 서버에 못 들어갈 수도 있어요.
server-group-newest = 서버에 들어가려면 없던 모드: 내 게임용 최신 버전

server-get-line = { $name } { $version }

server-near-line = { $name }: 서버는 { $theirs }, Modrinth에는 { $ours }

server-get-not-found = 내 게임에 맞는 것을 Modrinth에서 찾지 못했어요({ $n }): { $names }. 어디서 구할 수 있는지 서버 주인에게 물어보세요. 서버마다 자기 모드팩 파일이 있는 경우가 많아요. 지금 인터넷이 안 되면 나중에 다시 해 보세요.

server-get-none = 내 게임에 맞는 이 모드들을 Modrinth에서 찾지 못했어요. 서버 주인에게 모드팩 파일을 받으세요.
