# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = ‘{ $name }’ 설정
settings-mod-about = 모드 자체에 있는 설정과 같아요. 저장한 건 ‘{ history-title }’에서 되돌릴 수 있어요.
settings-server-about = 서버의 설정 파일이에요. 저장한 건 이 서버의 ‘{ history-title }’에서 되돌릴 수 있어요.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = 서버와 서버 모드의 설정 파일이에요. 망가진 파일이 맨 위에 나와요. 그 때문에 서버가 켜지지 않을 수 있어요. 저장한 건 이 서버의 ‘{ history-title }’에서 되돌릴 수 있어요.
settings-shader-title = 셰이더 ‘{ $name }’
settings-shader-about = Iris에 있는 설정과 같아요. 이 셰이더로 게임을 시작하면 적용돼요.
settings-all-title = 모드 설정
settings-all-about = 모든 모드의 설정 파일과 셰이더예요. 망가진 파일이 맨 위에 있어요. 이것 때문에 게임이 시작되지 않을 수 있어요.
settings-search = 설정 찾기
settings-loading = 설정을 읽는 중…
settings-save = 저장
    .tip = 먼저 무엇이 바뀌는지 보여 줘요. 예전 파일은 백업으로 옮겨져서 되돌릴 수 있어요.
settings-undo = 변경 취소
    .tip = 모두 지금 파일에 쓰인 대로 되돌려요
settings-undo-ask = 변경을 취소할까요?
    .text = 모두 지금 파일에 쓰인 대로 돌아가요.
    .stay = 그대로 두기
settings-changed = 설정 { $n }개가 바뀌었어요. 아직 저장하지 않았어요
settings-changed-some = 아직 저장하지 않은 변경이 있어요
settings-defaults = 초기화
    .tip = 셰이더의 모든 설정을 제작자가 정한 대로 되돌려요

settings-leave = 변경 내용을 저장할까요?
    .text = 설정이 바뀌었지만 아직 저장하지 않았어요.
settings-leave-drop = 저장 안 함
settings-leave-stay = 취소

settings-check = 무엇이 바뀌는지 확인
    .text = 맞게 됐나요? 실수로 바뀐 게 있으면 옆의 ‘되돌리기’를 눌러요.
settings-check-warn = 맞지 않는 값이면 모드나 셰이더가 망가져서 게임이 안 켜질 수 있어요. 그럴 땐 ‘{ history-title }’에서 되돌릴 수 있어요.
settings-check-wait = 몇 초 기다리면서 목록을 봐요. 실수로 바뀐 게 있을지도 몰라요
settings-check-back = 설정으로 돌아가기
    .tip = 아직 아무것도 저장하지 않아요
settings-check-keep = 되돌리기
    .tip = 원래대로 두기: { $value }
settings-check-new = 새 설정: { $value }
settings-check-gone = 파일에서 빠짐, 원래: { $value }
settings-check-text-only = ‘{ $file }’의 텍스트가 변경됐어요.

settings-none = 이 모드에는 Modivi가 바꿀 수 있는 설정 파일이 없어요.
settings-nothing-found = 찾은 게 없어요.
settings-key-tip = 파일 속 위치: { $key }
settings-tip-range = { $from }부터 { $to }까지 가능해요
settings-tip-default = 기본값: { $value }
settings-default = 기본값
    .tip = 모드가 정한 값으로 되돌려요: { $value }
settings-on = 켜짐
settings-off = 꺼짐
settings-more = { $n }개 더 보기
settings-as-text = 텍스트로
    .tip = 파일 전체를 쓰인 그대로 보여 주고 직접 고쳐요
settings-as-list = 목록으로
settings-file-gone = 이 파일은 아직 없어요. 게임을 시작하면 모드가 다시 만들어요.
settings-locked = 이 파일은 Modivi가 바꾸지 않아요. 글자가 옛날 방식으로 저장돼 있어서 저장하면 글자가 깨져요.
settings-only-lists = 여기에는 목록만 있어요. 파일을 텍스트로 열면 고칠 수 있어요.
settings-not-sure = Modivi가 이 파일을 완전히 이해하지 못해요. 텍스트로만 바꿀 수 있고, Modivi가 오류를 확인하지 않아요.
settings-text-ok = 오류 없음
settings-text-bad = { $line }번째 줄 오류: { $why }.

settings-broken-title = 이 파일은 망가졌어요
settings-broken-text = { $line }번째 줄 오류: { $why }. 파일이 이대로면 게임이 시작되지 않을 수 있어요.
settings-back-good = 원래대로 되돌리기
    .tip = 이 파일의 마지막 정상 사본을 다시 넣어요. 사본은 Modivi가 알아서 남겨 둬요.
settings-reset = 초기화
    .tip = 파일을 백업으로 옮겨요. 게임을 시작하면 모드가 원래 모양으로 다시 써요.
settings-mend = 직접 고치기

settings-why-empty = 파일이 비어 있음
settings-why-cut = 파일이 중간에 끊김, 닫는 괄호가 없음
settings-why-quote = 따옴표가 닫히지 않음
settings-why-comment = 주석이 닫히지 않음
settings-why-colon = 설정 이름 뒤에 콜론이 없음
settings-why-comma = 설정 사이에 쉼표가 없음
settings-why-extra = 파일 끝 뒤에 쓸데없는 것이 있음
settings-why-odd = 알 수 없는 내용이 있음

settings-shader-none = 이 셰이더에는 자체 설정이 없어요.
settings-shader-main = 메인
settings-shader-profile = 프로필
    .tip = 셰이더 제작자가 준비한 설정 묶음이에요. 가장 빠른 것부터 가장 예쁜 것까지 있어요.
settings-shader-own = 사용자 지정

# In place of the lists when there is nothing in them.
settings-all-empty = 아직 설정이 없어요. 모드는 게임이 함께 실행될 때 설정 파일을 만들어요.
settings-all-broken = 망가짐
settings-all-mods = 모드
settings-all-shaders = 셰이더
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = 서버 파일
settings-all-other = 기타 파일
    .text = 이 파일들은 이름으로 모드와 연결하지 못했어요.
settings-all-files = 설정 파일 { $n }개
settings-all-broken-pill = 망가짐

settings-rejected = 이 값은 쓸 수 없어 이전 값을 유지했어요.

## File navigation, sources and external changes
settings-unread = 파일을 읽지 못했어요. { $why }
settings-shader-new = 저장하면 파일이 생성돼요.
settings-invalid = 값과 형식을 확인하세요.
settings-source-mod = 제작자의 언어 파일
settings-source-file = 파일의 주석
settings-source-key = Modivi가 키에서 이름을 만들었어요.
settings-source = 이름 출처
settings-tip-text = Modivi 팁 · 텍스트로 열면 수정한 내용을 볼 수 있어요.
settings-external = 파일이 변경되었거나 사용할 수 없어요. 초안은 이 창에 남아 있어요.
settings-initial = 열었을 때
settings-on-disk = 현재 파일
settings-draft = 초안
settings-compare = 버전 비교
settings-take-disk = 이 파일의 수정 사항 버리기
settings-keep-mine = 내 값 적용
settings-no-merge = 안전하게 병합할 수 없어요. 초안을 버리기 전에 필요한 글을 복사하세요.
settings-old-copy = 정상 사본에 최신 변경 사항이 없을 수 있어요. 교체 전에 확인하세요.
settings-files-changed = 수정한 파일 · { $n }
settings-files-tip = 다음 단계에서 파일을 선택하세요. 다른 변경 사항은 편집기에 남아요.
