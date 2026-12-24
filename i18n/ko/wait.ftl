# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names }, { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] 오늘 { $time }에 확인했어요.
        [1] 어제 { $time }에 확인했어요.
       *[other] { $when }에 확인했어요.
    }
wait-count = 모드 { $all }개 중 { $n }개가 준비됐어요.

wait-page = 모드 기다리기
    .about = 꼭 있어야 넘어갈 모드를 골라 두면, 그중 어떤 것이 { $version }용으로 나왔는지 “{ main-nav-home }”에서 볼 수 있어요.
    .go = { $version } 기다리기…
wait-page-next = 다음 버전 기다리기
    .about = Minecraft 새 버전이 나오면 어떤 모드가 준비됐는지 “{ main-nav-home }”에서 볼 수 있어요.
    .go = 다음 버전 기다리기
wait-page-waiting = 모드 { $n }개를 기다리는 중
wait-page-names = { $names }.
wait-who = 모드 고르기…
wait-stop = 그만 기다리기

wait-choose = Minecraft { $version } 기다리기
    .about = 꼭 있어야 넘어갈 모드를 고르세요. 고른 모드가 모두 { $version }용으로 나오면 “{ main-nav-home }”에 넘어가는 버튼이 생겨요.
    .ok = 기다리기
wait-choose-ready = 모드 { $all }개 중 { $n }개는 이미 준비됐어요
wait-choose-list = 아직 준비되지 않은 모드
wait-choose-risk = 이 모드가 없으면 { $place }에서 물건이 사라져요
wait-choose-held = 모드는 나왔지만 필요한 { $kind ->
        [library] 라이브러리
       *[mod] 모드
    } { $needs }: 아직 안 나왔어요
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = 모드는 나왔지만 아직 함께 작동하지 않아요: { $needs }
wait-choose-stale = 1년 넘게 업데이트가 없어서 안 나올 수도 있어요
wait-choose-updated = { $ago } 업데이트됨
wait-choose-not-yet = 맞는 버전이 아직 없어요
wait-choose-libraries = 라이브러리는 고르지 않아도 돼요. 필요한 라이브러리까지 나와야 모드가 준비된 것으로 봐요.
wait-choose-unknown = { $n ->
        [1] Modrinth에 없는 모드라 알아볼 수 없어요: { $names }. 제작자 페이지를 확인하세요.
       *[other] Modrinth에 없는 모드들이라 알아볼 수 없어요: { $names }. 제작자 페이지를 확인하세요.
    }
wait-choose-net = 기다리는 동안 Modivi가 하루에 한 번 Modrinth와 { $loader }에 무엇이 나왔는지 물어봐요.

wait-home = Minecraft { $version } 기다리는 중
wait-home-next = Minecraft 다음 버전을 기다리는 중
    .text = 지금 가장 새 버전은 { $version }이고, 이미 설치되어 있어요. 다음 버전이 나오면 어떤 모드가 준비됐는지 보여 줄게요.
wait-home-ready = 기다리던 모드가 모두 Minecraft { $version }용으로 나왔어요
wait-home-off = { $n ->
        [1] 아직 안 나와서 넘어가면 꺼질 모드: { $names }.
       *[other] 아직 안 나와서 넘어가면 꺼질 모드들: { $names }.
    }
wait-home-asking = 무엇이 나왔는지 알아보는 중…
wait-home-silent = 무엇이 나왔는지 아직 알아내지 못했어요. 나중에 다시 해 볼게요.
wait-home-loader = 이 버전용 { $loader }: 아직 안 나왔어요. 없으면 모드가 작동하지 않아요.
wait-home-newer = { $version } 버전이 벌써 나와서 모드가 바로 그 버전용으로 나올 수 있어요.
wait-home-held = 남은 모드는 { $name } 하나예요. 모드는 나왔지만 필요한 { $kind ->
        [library] 라이브러리
       *[mod] 모드
    } { $needs }: 아직 안 나왔어요.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = 남은 모드는 { $name } 하나예요. 모드는 나왔지만 아직 함께 작동하지 않아요: { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = 새 버전은 나왔어요. 파일만 확인하면 돼요.
wait-home-part = { $n ->
        [1] 나온 모드: { $came }.
       *[other] 나온 모드들: { $came }.
    } 아직 기다리는 모드: { $rest }.
wait-home-names = 아직 기다리는 모드: { $names }.
wait-home-old = { $site ->
        [none] { $ago } 상태예요. 그 뒤로 연결이 안 돼요.
       *[other] { $ago } 상태예요. 그 뒤로 { $site }에서 답이 없어요.
    }
wait-newer = { $version } 기다리기
wait-how = 넘어가는 방법
wait-absent = { $version }용 모드 { $n }개를 더 기다리는 중
    .about = { $names }. 나오면 여기서 설치할 수 있어요.
wait-put = { $version }용이 나왔어요: { $names }
    .ok = 설치
wait-missing = 게임을 설치할 때 이 모드들은 { $version }용이 없었어요. 나오면 ‘{ main-nav-home }’에 ‘{ wait-put.ok }’ 버튼이 나타나요.
wait-missing-out = { $name }: 벌써 나왔어요
