crash-what-block = 블록

crash-what-mob = 몹

crash-what-item = 아이템

crash-what-picture = 그림

crash-when = { $month }월 { $day }일 { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = 컴퓨터 [메모리](term-ram)가 모자라서 [Java](term-java)가 멈췄어요. 게임을 하기 전에 브라우저와 무거운 프로그램을 닫아 주세요.

crash-pc-memory-too-much = 컴퓨터 [메모리](term-ram)가 모자라서 [Java](term-java)가 멈췄어요. 게임을 하기 전에 브라우저와 무거운 프로그램을 닫아 주세요. 게다가 게임에 너무 많이 줬어요. 컴퓨터는 { $pc } GB인데 게임에 { $now } GB를 줬어요. { $give } GB만 주는 게 좋아요.

crash-memory-give = 게임의 [메모리](term-game-memory)가 모자랐어요. 게임이 쓸 수 있던 양은 { $now } GB였어요. { $give } GB를 주세요. 컴퓨터가 { $pc } GB라서 다른 프로그램도 충분해요.

crash-memory-max = 게임의 [메모리](term-game-memory)가 모자랐는데, { $now } GB보다 더 줄 수는 없어요. 컴퓨터가 { $pc } GB밖에 안 돼요. 게임 설정에서 렌더 거리를 줄이거나 모드를 줄이면 도움이 돼요.

crash-memory-launcher = 게임의 [메모리](term-game-memory)가 모자랐어요. 더 주세요. Minecraft 런처에서 ‘설치’를 열고 내 버전을 고른 다음 ‘더 보기’를 누르세요. 그리고 ‘[JVM 인수](term-jvm-args)’에서 -Xmx 뒤의 숫자를 키우세요 (-Xmx6G는 6 GB예요).

crash-memory-launcher-had = 게임의 [메모리](term-game-memory)가 모자랐어요 (최대 { $mb } MB였어요). 더 주세요. Minecraft 런처에서 ‘설치’를 열고 내 버전을 고른 다음 ‘더 보기’를 누르세요. 그리고 ‘[JVM 인수](term-jvm-args)’에서 -Xmx 뒤의 숫자를 키우세요 (-Xmx6G는 6 GB예요).

crash-memory-other = 게임의 [메모리](term-game-memory)가 모자랐어요. 더 주세요. { $launcher }에서 이 인스턴스의 설정을 열고 메모리를 늘리세요.

crash-memory-other-had = 게임의 [메모리](term-game-memory)가 모자랐어요 (최대 { $mb } MB였어요). 더 주세요. { $launcher }에서 이 인스턴스의 설정을 열고 메모리를 늘리세요.

crash-java-mod = ‘{ $name }’ 모드는 더 새로운 Minecraft용이에요. 필요한 [Java](term-java)는 { $need } 버전인데, 게임은 Java { $have } 버전으로 돌아가요. 내 게임에 맞는 모드 버전을 설치하세요.

crash-java-some = 어떤 모드는 더 새로운 Minecraft용이에요. 필요한 [Java](term-java)는 { $need } 버전인데, 게임은 Java { $have } 버전으로 돌아가요. 내 게임 버전에 맞는 모드를 설치하세요.

crash-java-newer = 어떤 모드는 내 게임보다 더 새로운 Minecraft용이에요. 내 게임 버전에 맞는 모드를 설치하세요.

crash-missing-in-game = { $who ->
        [named] ‘{ $name }’ 모드가
       *[some] 어떤 모드가
    } 찾는 것이 게임 안에 없어요. 다른 Minecraft 버전용으로 만들어졌어요. 내 게임에 맞는 버전을 설치하세요.

crash-missing-in-mod = { $who ->
        [named] ‘{ $name }’ 모드가
       *[some] 어떤 모드가
    } 찾는 것이 ‘{ $owner }’ 모드 안에 없어요. 서로 버전이 맞지 않아요. 둘 다 업데이트하세요. 최근에 ‘{ $owner }’ 모드를 업데이트했다면 이전 버전으로 되돌려도 돼요.

crash-missing-mod = { $who ->
        [named] ‘{ $name }’ 모드는
       *[some] 어떤 모드는
    } 다른 모드의 한 부분({ $part })을 찾는데 없어요. 모드가 하나 더 필요한 것 같아요. 모드 페이지에 필요한 모드가 적혀 있어요.

crash-mixin = ‘{ $name }’ 모드는 자기 코드를 게임에 끼워 넣지 못했어요. 다른 Minecraft 버전용이거나 다른 모드와 부딪힐 때 이래요. 업데이트하거나 꺼 보세요.

crash-loading = ‘{ $name }’ 모드를 불러오지 못해서 게임이 멈췄어요. 다른 Minecraft 버전용이거나 모드에 오류가 있을 때 이래요. 업데이트하거나 꺼 보세요.

crash-disk-full = 디스크 공간이 가득 차서 게임이 파일을 쓰지 못했어요. 공간을 비워 주세요. ‘{ space-title }’에서 무엇이 가장 큰지 볼 수 있어요.

crash-gpu = 게임이 약한 그래픽 카드로 실행됐어요 (‘{ $used }’). 컴퓨터에는 더 센 카드가 있어요 (‘{ $better }’). { $os ->
    [windows] Minecraft가 센 카드를 쓰게 해 주세요. Windows 그래픽 설정에서 ‘{ $browse }’ 버튼을 누르고, { $java ->
            [found] 게임의 Java를 고르고 (경로는 버튼으로 복사할 수 있어요)
           *[unknown] 게임을 실행하는 javaw.exe를 고르고
        } ‘{ $high }’ 옵션을 고르세요.
    [macos] 센 카드를 쓰게 하려면 macOS 배터리 설정에서 그래픽 자동 전환을 끄세요.
   *[other] 센 카드로 게임을 실행하세요. 많은 런처에 그런 설정이 있어요. 없으면 환경 변수 DRI_PRIME=1이 도움이 돼요 (NVIDIA 카드라면 prime-run 명령).
}
crash-browse = 찾아보기
crash-high-performance = 고성능

crash-driver = 게임이 아니라 그래픽 드라이버에 문제가 생겼어요. 대부분 그래픽 카드 회사 사이트에서 최신 드라이버를 설치하면 해결돼요.

crash-driver-vendor = 게임이 아니라 그래픽 드라이버에 문제가 생겼어요. 대부분 { $vendor } 사이트에서 최신 드라이버를 설치하면 해결돼요.

crash-maximum = { $rule } 이하
crash-fabric-missing = 당시 { $owner }에 필요한 { $target }이(가) 없었어요.
crash-fabric-conflict = { $owner }은(는) { $target }와(과) 호환되지 않아요. 당시에는 { $found } 버전이 설치돼 있었어요.
crash-fabric-version = { $owner }에 { $target }이(가) 필요했어요. 당시에는 { $found } 버전이 설치돼 있었어요.
crash-fabric-unknown = { $name } — 활성 버전을 확인할 수 없어요
crash-fabric-now = 현재 게임 · { $list }
crash-startup = 모드 로더가 게임 실행을 거부했어요. 모자란 모드가 있거나 서로 맞지 않아요. ‘내 게임’ 페이지를 보세요. 고치는 버튼이 이미 있을 거예요.

crash-shaders-not-it = 셰이더 탓이 아니에요. 셰이더를 켜도, 꺼도 게임이 튕겼어요.

crash-shaders-on = 튕겼을 때 켜져 있던 셰이더: { $names }

crash-shaders-try = 튕겼을 때 켜져 있던 셰이더: { $names }. 다른 셰이더를 써 보거나 셰이더 없이 해 보세요. 튕김이 없어지면 셰이더 탓이에요.

crash-suspect-gone = ‘{ $name }’ 모드는 그 뒤에 이미 뺐어요. 튕김이 다시 안 생기면 그 모드 탓이었어요.

crash-suspect-updated = ‘{ $name }’ 모드는 그 뒤에 업데이트됐어요 (전에는 { $then }, 지금은 { $now }). 오류가 이미 고쳐졌을 수 있어요.

crash-suspect-off = ‘{ $name }’ 모드를 끄고 게임에서 같은 동작을 해 보세요. 모드를 다시 켠 뒤 결과를 비교하세요.

crash-suspect-several = 보고서만으로는 이 모드들 중 어느 것 탓인지 알 수 없어요. ‘{ $name }’ 모드부터 하나씩 확인해 보세요. 모드를 끄고, 게임에서 같은 동작을 해 본 뒤 다시 켜세요. 어떤 모드를 껐을 때 튕기지 않으면 아마 그 모드 탓일 거예요.

crash-no-suspect = 보고서만으로는 어느 모드 탓인지 알 수 없어요. 계속 튕기면 보고서를 열어서 모드를 모아 준 사람이나 모드를 만든 사람에게 보여 주세요.

crash-only-engine = 오류에는 거의 모든 것이 지나가는 모드만 보여요. 그런 모드는 잘못한 일이 드물어요. 계속 튕기면 그중 한 모드를 만든 사람에게 보고서를 보여 주세요.

crash-pack = 리소스 팩도 잠시 꺼 볼 수 있어요: ‘{ $name }’. 이 팩이 게임이 튕긴 곳을 바꿔요.
