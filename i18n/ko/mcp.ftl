mcp-title = AI 앱
mcp-about = 이 컴퓨터의 Claude, ChatGPT나 다른 AI가 Modivi를 통해 내 모드를 다룰 수 있게 돼요. Modivi 안에는 AI가 없어요.
mcp-tools = AI가 Modivi에 물어보도록 허용
    .hint = 모드, 문제, 튕김, 설정과 세계 이름을 보게 돼요.
mcp-deeds = 게임을 바꿀 수 있음
    .hint = 모드를 설치하고 업데이트하고 끄고, 설정을 바꿔요. 먼저 계획을 보여 줘요.
mcp-alone = ‘{ mcp-plan-yes }’ 버튼 없이 바로 하기
    .hint = AI가 스스로 정해요. ‘{ history-title }’에서 되돌릴 수 있어요.
mcp-private = Modivi의 답은 내가 연결한 AI에게 전달돼요.
    .hint = 컴퓨터 사용자 이름, 닉네임, 폴더, 서버 주소와 채팅은 Modivi가 답에서 빼요.
mcp-past = 체크 표시는 AI가 Modivi를 통해 하는 일에 적용돼요.
    .hint = AI가 컴퓨터 파일에 직접 접근할 수 있으면 Modivi 없이도 게임을 바꿀 수 있어요. 그런 변경은 Modivi가 되돌릴 수 없어요.
mcp-connect-open = 연결…
mcp-history = AI가 바꾼 것
mcp-moved = Modivi가 이제 다른 곳에 있어서 AI가 찾지 못해요. 다시 연결해 주세요.
mcp-connect = AI 연결하기
mcp-connect-needs = 이 컴퓨터에 앱이 있어야 해요. 브라우저나 휴대폰에서는 안 돼요.
mcp-connect-place = AI는 지금 있는 자리에서 Modivi를 실행하는데, 이 폴더는 비워질 수 있어요. 먼저 Modivi를 오래 둘 곳으로 옮기세요.
mcp-connect-drag = Modivi가 임시 위치에서 열려 있어서 나중에는 AI가 그곳에서 찾을 수 없어요. Modivi를 ‘응용 프로그램’ 폴더로 드래그한 다음 거기서 여세요.
mcp-claude = Claude
mcp-claude-about = Claude가 Modivi 페이지를 열면 거기서 ‘설치’를 누르세요. 빨간 경고는 파일로 넣는 모든 확장 프로그램에 나와요.
mcp-claude-connect = Claude에 연결
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT가 Modivi 페이지를 열면 거기서 ‘연결’을 누르세요. Codex도 함께 연결돼요.
mcp-chatgpt-again = ChatGPT에 이미 Modivi가 있으면 먼저 삭제한 다음 연결하세요. 그러지 않으면 ChatGPT가 계속 예전 위치에서 Modivi를 실행해요.
mcp-chatgpt-connect = ChatGPT에 연결
mcp-connect-shown = { $app }에 Modivi 페이지가 열렸어요.
mcp-connect-none = 이 컴퓨터에서 { $app } 앱을 찾지 못했어요.
mcp-connect-failed = { $app }에서 Modivi 페이지를 열지 못했어요.
mcp-other = 다른 앱
mcp-other-about = MCP로 프로그램을 연결할 수 있는 앱이면 돼요: LM Studio, Claude Code.
mcp-other-copy = 설정 복사
mcp-other-copied = 복사했어요. 앱 설정에 붙여 넣으세요.
mcp-connect-then = 그다음 AI에게 평소 쓰는 말로 적으세요. 예: “Modivi로 게임이 왜 튕기는지 보고 고쳐 줘”.
mcp-connect-age = 나이 규칙은 AI마다 달라요
mcp-page = 내 Minecraft: Java Edition의 모드, 튕김, 설정. Modivi에서 허용했을 때만 바꿔요.
mcp-page-short = 내 Minecraft: Java Edition의 모드, 튕김, 설정
mcp-alone-ask = AI가 스스로 정하게 할까요?
mcp-alone-does = 묻지 않고 바로 모드를 설치하고 업데이트하고 끄고, 설정을 바꿔요. 모드는 Modrinth에서만 받고, 예전 파일은 사본에 남아요.
mcp-alone-risk = AI는 틀릴 수도 있고, 남이 쓴 모드 설명을 믿을 수도 있어요. 영구적으로 지우거나 세계를 바꾸지는 못해요. 새로 나온 잘 알려지지 않은 모드는 그래도 내가 버튼을 누를 때까지 기다려요.
mcp-alone-yes = 허용
mcp-plan = AI가 변경 { $n }개를 제안해요
mcp-plan-reads = AI가 변경을 제안해요
mcp-plan-reading = 어떻게 될지 확인하고 있어요…
mcp-plan-back = AI가 원래대로 되돌리려고 해요
mcp-plan-from = { $app } · { $ago } · 게임 { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = AI
mcp-plan-words = AI가 쓴 말이고, Modivi가 확인한 내용은 아니에요:
mcp-plan-changed = 그사이 게임 파일이 바뀌어서 계획을 다시 계산했어요. 한 번 더 살펴보세요.
mcp-plan-yes = 적용
mcp-plan-no = 거절
mcp-do = { $act ->
        [update] { $name } 업데이트
        [older] { $name } 이전 버전으로 되돌리기
        [add] { $name } 설치
        [on] { $name } 켜기
        [off] { $name } 끄기
        [remove] { $name } 빼기
       *[copy] 세계 ‘{ $name }’ 복사
    }
mcp-do-settings = 모드 ‘{ $name }’ 설정
mcp-do-options = 게임 설정
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · Modrinth에서
mcp-how-worlds = { $place }에 이 모드의 블록이나 아이템이 있어요. { $lost ->
        [off] 모드가 없으면 사라져요
       *[older] 이전 버전에서는 일부가 사라져요
    }. { $copy ->
        [made] { $n ->
            [1] 먼저 Modivi가 이 세계를 복사해요.
           *[other] 먼저 Modivi가 이 세계들을 복사해요.
        }
       *[there] { $n ->
            [1] 이 세계의 사본은 이미 있어요.
           *[other] 이 세계들의 사본은 이미 있어요.
        }
    }
mcp-wait-copy = 세계 ‘{ $world }’을(를) 복사할 수 없어요: { $why }
mcp-wait-room = 세계 사본을 만들 공간이 { $lack } 모자라요.
mcp-wait-unread = ‘{ $name }’ { $version } 파일을 읽지 못해서 다른 모드와 맞는지 알 수 없어요.
mcp-wait-new = ‘{ $name }’은(는) 새로 나온 잘 알려지지 않은 모드예요: 다운로드 { $loads }회, Modrinth에 올라온 지 { $days }일.
mcp-task = AI의 계획: 변경 { $n }개
mcp-task-back = AI가 바꾼 것 되돌리기
mcp-failed = AI의 계획이 잘되지 않았어요. 바뀐 건 없어요
mcp-failed-back = AI의 변경을 되돌리지 못했어요
mcp-did = AI가 { $n }개를 바꿨어요
mcp-did-words = { $ago } · AI의 말: ‘{ $why }’
mcp-did-copied = { $n ->
        [1] 복사한 세계: { $names }
       *[other] 복사한 세계: { $names }
    }
mcp-did-fine = 그 뒤에 Modivi가 게임을 확인했어요. 문제없어요.
mcp-did-seen = 알겠어요
mcp-did-undo = 원래대로 되돌리기
mcp-did-more = 그 밖에 { $n }개
