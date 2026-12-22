update-note = { $beta ->
        [0] Modivi 새 버전이 나왔어요: { $version }
       *[other] Modivi 베타 버전이 나왔어요: { $version }
    }

update-note-open = 새로운 점
update-note-compact =
    { $note }
    { $button }

update-note-getting = 새 Modivi를 내려받는 중… { $percent }%

update-note-ready = 새 Modivi를 내려받고 확인했어요

update-window = { $beta ->
        [0] Modivi 새 버전: { $version }
       *[other] Modivi 새 베타 버전: { $version }
    }

update-window-have = 지금 쓰는 버전: { $version }

update-kicker = { $beta ->
        [0] 버전 { $version }
       *[other] 베타 버전 { $version }
    }

update-news-none = 무엇이 바뀌었는지 적혀 있지 않아요.

update-go = 업데이트
    .tip = 새 버전을 GitHub에서 내려받아 온전한지 확인한 다음, 지금 것과 바꿔 놓을게요. 지금 것은 새 버전이 실행될 때까지 남겨 둬요.

update-later = 나중에

update-page = GitHub 페이지
    .tip = 이 버전을 GitHub 사이트에서 열기

update-beta = 베타 버전이에요. 거의 완성됐지만 오류가 있을 수 있어요. 문제가 생기면 이전 버전을 GitHub에서 내려받을 수 있어요.

update-no-file = 여기에는 내 시스템에 맞는 완성된 파일이 없어요. GitHub 페이지에서 받을 수 있어요.

update-getting = { $total } 중 { $done } 받음

update-cancel = { common-stop }

update-ready = 다 됐어요: 새 버전을 넣고 확인했어요. 지금 Modivi를 다시 시작할까요?

update-ready-later = 지금이 아니면, 다음에 Modivi를 실행할 때 새 버전이 저절로 열려요.

update-restart = 다시 시작
    .busy = 변경이 끝날 때까지 기다려 주세요

update-not-now = { update-later }

update-restarting = 새 버전을 여는 중…

update-failed = 업데이트하지 못했어요: { $error }

update-error-answer = GitHub가 알 수 없는 답을 보냈어요

update-error-busy = GitHub가 기다려 달래요. 지금 이 컴퓨터에서 질문이 너무 많아요. 한 시간 뒤에 다시 해 보세요

update-error-sums = 이 버전에는 파일을 확인하는 목록이 없어요. 확인하지 못한 파일은 넣지 않아요

update-error-damaged = 내려받은 파일이 GitHub에 있는 것과 달라요. 오는 길에 망가졌어요. 아무것도 바꾸지 않았어요

update-error-folder = Modivi가 있는 폴더의 파일을 바꿀 권한이 없어요. GitHub 페이지에서 새 버전을 내려받아 지금 것과 바꿔 주세요

update-error-start = 새 버전이 실행되지 않아서 이전 버전으로 되돌렸어요

update-error-start-file = 새 버전이 실행되지 않았어요. 이전 버전은 여기 있어요: { $file }. 이름에서 ‘.old’를 지우면 다시 쓸 수 있어요

update-done = Modivi를 업데이트했어요. 지금 버전: { $version }

update-news-kicker = { $version }의 새로운 점

update-news-title = Modivi의 새로운 점

update-news-again = 이 글은 설정에서 다시 열 수 있어요.

update-news-ok = 알겠어요

update-section = Modivi 업데이트

update-auto = Modivi 새 버전 알려 주기

update-auto-hint = 하루에 한 번 GitHub에 새 버전이 나왔는지 물어봐요. 내려받는 건 직접 ‘업데이트’를 눌렀을 때만이에요.

update-betas = Modivi 베타 버전도 알려 주기
update-betas-hint = 베타는 거의 완성됐지만 오류가 있을 수 있어요. 체크하지 않으면 안정 버전만 알려 줄게요.
update-betas-stays = 더 새로운 안정 버전이 나올 때까지 Modivi는 이 베타 버전으로 남아 있어요.

update-version = { $beta ->
        [0] 지금 버전: { $version }
       *[other] 지금 쓰는 베타 버전: { $version }
    }

update-check = 지금 확인
    .tip = 새 버전이 있는지 GitHub에 물어보기

update-found = { $beta ->
        [0] { $version } 버전이 나왔어요: 새로운 점 보기
       *[other] { $version } 베타 버전이 나왔어요: 새로운 점 보기
    }

update-latest = 가장 새 버전을 쓰고 있어요.

update-latest-stable = 더 새로운 안정 버전은 아직 없어요.

update-news-open = { $version } 버전의 새로운 점

update-check-failed = 확인하지 못했어요: { $error }
