no_window-title = Modivi가 열리지 않았어요
no_window-text =
    Modivi 창을 열 수 없었어요. 대부분 그래픽 카드 때문이에요. 창은 OpenGL로 그리는데, 이것은 그래픽 드라이버에 들어 있어요.

    1. 그래픽 드라이버를 업데이트하세요(Intel, AMD, NVIDIA).
    2. 이 컴퓨터에 원격으로 접속했거나 Modivi를 가상 머신에서 열었다면, 컴퓨터에서 직접 여세요.

    오류 내용: { $error }

no_window-why = Modivi 창은 OpenGL로 그리고, OpenGL이 작동하지 않으면 Direct3D로 그려요. 둘 다 그래픽 드라이버에 들어 있어요. 여기서는 둘 다 시작되지 않았어요.
no_window-do-update = 그래픽 드라이버를 업데이트하고 컴퓨터를 다시 시작하세요. 새 드라이버는 { $maker } 사이트에 있고, 노트북이라면 노트북 회사 사이트에도 있어요.
no_window-do-update-any = 그래픽 드라이버를 업데이트하고 컴퓨터를 다시 시작하세요. 새 드라이버는 그래픽 카드나 컴퓨터를 만든 회사 사이트에 있어요.
no_window-do-install = { $maker } 그래픽 카드의 드라이버가 설치되어 있지 않아요. Windows가 기본 드라이버로 그리고 있는데, 그 OpenGL은 너무 오래됐어요. { $maker } 사이트에서 드라이버를 설치하고 컴퓨터를 다시 시작하세요.
no_window-do-broken = Windows에 따르면 그래픽 카드가 작동하지 않아요(코드 { $code }). 이유는 장치 관리자의 그래픽 카드 속성에 적혀 있어요. 대부분 드라이버를 다시 설치하고 컴퓨터를 다시 시작하면 해결돼요.
no_window-do-remote = 이 컴퓨터에 원격으로 접속했는데, 그러면 OpenGL이 작동하지 않을 때가 많아요. 컴퓨터에서 직접 Modivi를 여세요.
no_window-do-machine = Modivi가 가상 머신({ $machine })에서 열렸는데, 그 그래픽 카드로는 필요한 OpenGL을 쓸 수 없어요. 가상 머신 설정에서 3D 가속을 켜거나 일반 컴퓨터에서 Modivi를 여세요.
no_window-do-again = 지금은 OpenGL이 응답해요. Modivi를 다시 여세요. 그래도 창이 나타나지 않으면 그래픽 드라이버를 업데이트하세요.
no_window-card = 그래픽 카드: { $name }, 드라이버 { $version } ({ $year }-{ $month }-{ $day })
no_window-card-bare = 그래픽 카드: { $name }
no_window-error = Windows 오류: { $said } ({ $call }, { $code })
no_window-error-none = Windows가 이유를 알려 주지 않았어요 ({ $call })
no_window-error-old = 이곳의 OpenGL: { $version }. Modivi에는 2.0 이상이 필요해요.
no_window-error-other = 오류 내용: { $error }
no_window-site = { $maker } 사이트 열기
no_window-copy = 복사
no_window-copied = 복사했어요.
