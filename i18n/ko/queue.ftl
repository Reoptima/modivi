queue-more = 자세히
queue-go-on = 계속
    .tip = 남은 일을 하고, 받다 만 파일은 멈춘 곳부터 이어서 받아요.
queue-pause-tip = 작업을 멈춰요. 받은 것은 남고, 언제든 계속할 수 있어요. 멈춘 곳부터 이어서 받아요.
queue-line-reading = 게임을 확인하는 중…
queue-line-pack = 모드팩에 뭐가 있는지 보는 중…
queue-line-getting = { $first } 받는 중 · { $mb }
queue-line-getting-two = { $first }, { $second } 받는 중 · { $mb }
queue-line-getting-more = { $first } 외 { $n }개 받는 중 · { $mb }
queue-line-mb = { $got } / { $size }
queue-line-parts = 나눠서
    .tip = ‘{ setup-parts }’가 켜져 있어요. 여기서는 다운로드가 멈췄어서 파일을 작게 나눠 받고 있어요. 느리지만 받아져요. ‘{ setup-title }’에서 끌 수 있어요.
queue-line-doing = { $task }…
queue-line-checking = 결과를 확인하는 중…
queue-line-pausing = 일시 정지하는 중…
queue-line-paused = 일시 정지됨: { $task }
queue-line-paused-mb = 일시 정지됨: { $task } · { $mb }
queue-line-game = 게임을 닫으면 마저 할게요: { $task }
queue-line-launcher = Minecraft 런처를 닫으면 마저 할게요: { $task }
queue-line-offline = 인터넷이 끊겼어요. 다시 연결되면 알아서 이어 갈게요
queue-line-more = 대기열에 { $n }개 더
queue-line-play = 그다음 게임을 열게요
queue-line-done = 완료: { $task }
queue-line-failed = 안 된 것: { $n } / { $total }
queue-line-decide = { $n ->
    [1] 작업 하나가 결정을 기다려요
   *[other] 결정을 기다리는 작업: { $n }개
}
queue-title = 진행 상황
queue-decide = 결정이 필요해요
queue-now = 지금: { $task }
queue-now-paused = 일시 정지됨: { $task }
queue-cancel-rest = 나머지 취소
    .tip = 이미 들어간 것은 남고, 나머지는 하지 않아요. ‘{ history-title }’에서 되돌릴 수 있어요.
queue-next = 다음
queue-done = 완료
queue-remove = 대기열에서 빼기
queue-button-named = { $button }: ‘{ $task }’
queue-parts = 나눠서 받기
queue-pace-finding = 이 네트워크에 맞는 조각 크기를 찾는 중이에요.
queue-pace-small = 이 네트워크는 긴 다운로드를 끊어서, 파일을 작은 조각으로 받고 있어요. 더 느리지만 끝까지 받아져요.
queue-pace-few = 한꺼번에 많이 받으면 느려지는 네트워크라서, 동시에 받는 조각 수를 줄였어요. 더 느리지만 끝까지 받아져요.
queue-pace-usual = 네트워크가 평소처럼 작동해요. 조각이 커서 속도도 평소와 같아요.
queue-undo = 되돌리기
queue-space = 디스크 공간
queue-stopped = 멈춤
queue-stopped-left = 멈춤, 남은 변경 { $n }개
queue-in-game = ‘{ $game }’
queue-files-wait = 그리고 파일 { $n }개가 기다리는 중
queue-steps = { $done } / { $total } 완료
queue-old-stay = 새 버전이 도착할 때까지 옛 버전이 그대로 있어서 게임은 전처럼 돌아가요.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = 그래도 넣기
    .tip = 이 문제가 있어도 새 파일을 넣어요. 나중에 모두 되돌릴 수 있어요.
queue-hint = 더 설치해도 돼요. 새로 누른 것은 대기열에 들어가요. 모든 것은 ‘{ history-title }’에서 되돌릴 수 있어요.
queue-paused-hint = 일시 정지해도 아무것도 사라지지 않아요. 받은 것은 남고, ‘{ queue-go-on }’을 누르면 멈춘 곳부터 이어서 받아요. 그동안 게임해도 돼요. 예전 버전은 그대로 있어요.
queue-in-queue = 대기 중
queue-getting-pct = 받는 중, { $pct }%
queue-went = 완료
queue-not-got = 안 됨
queue-close = 아직 다 설치되지 않았어요
queue-close-state = { $done } / { $total } 완료{ $more ->
    [0] .
   *[other] , 대기열에 { $more }개 더.
}
queue-close-note = 지금 닫아도 끝난 것은 남아요. 나머지는 다음에 Modivi를 열 때 다시 제안할게요.
queue-close-beside = 새 게임이 아직 다 복사되지 않았어요. 지금 닫으면 새 게임이 생기지 않아요. 나중에 나란히 설치하기를 다시 해야 해요. 예전 게임은 바뀌지 않아요.
queue-close-new = 새 설치 설정이 아직 런처에 없어요. 지금 닫으면 생기지 않아요. 나중에 모드팩을 다시 설치해야 해요.
queue-close-wait = 기다리기
queue-close-now = 지금 닫기
queue-left = 지난번에 다 설치하지 못했어요
queue-left-note = 남은 변경 { $n }개. 지금 마저 설치할 수 있어요.
queue-left-go = 나머지 설치
queue-left-no = 안 할래요
queue-left-unmade = 설치 설정 ‘{ $name }’은(는) 아직 없어요. 지난번에 만들기 전에 Modivi가 닫혔어요.
queue-left-make = 설치
queue-task-in = { $task } (‘{ $game }’용)
queue-line-in = { $what } (‘{ $game }’용)
queue-line-stopped = 멈춤: { $task }
queue-line-server = 서버를 멈추면 마저 할게요: { $task }

queue-journal-error = 변경 사항을 적용했지만 평소처럼 기록을 저장할 수 없어요. ‘{ history-title }’에서 사본을 확인하세요.

queue-line-copying = 세계 ‘{ $world }’ 복사하는 중 · { $mb }
queue-line-copying-first = { $task }: ‘{ $world }’ 복사하는 중 · { $mb }
queue-line-putting = 세계 ‘{ $world }’ 되돌리는 중 · { $mb }
queue-copies-first = 로더와 모드는 사본이 모두 완성되고 확인된 다음에 바꿀게요.
queue-pause-copies = 완성된 사본은 남고, 만들던 사본은 나중에 처음부터 다시 시작해요.
queue-copies-beside = 예전 게임은 바뀌지 않아요. 사본만 가져와요.
queue-pause-beside = 지금까지 복사한 것은 남지 않아요. 나중에 처음부터 다시 복사해요.
