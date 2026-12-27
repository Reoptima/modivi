# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = 이 세계는 다른 게임 폴더에 있어요. Modivi에서 그 게임을 고르면 여기에 사본이 나와요.

## A copy made now
copies_view-make = 지금 세계 복사하기
# "backups": the folder's own name, as it is.
copies_view-make-where = 사본은 ‘backups’ 폴더에 있는 파일 하나예요. 게임도 자기 사본을 그곳에 넣어요.
copies_view-make-game = 게임이 열려 있어요. 게임을 닫으면 복사할 수 있어요.
# $error: why, a small letter first.
copies_view-make-cannot = 복사할 수 없어요: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = 최대 { $need }를 써요. 디스크에 { $free } 비어 있어요.
copies_view-make-need = 최대 { $need }를 써요.
copies_view-make-go = 사본 만들기
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = 공간이 모자라요. { $need }가 필요한데 디스크에 { $free }만 비어 있어요. { $lack }를 더 비워 주세요.

## While it goes. $got, $all: sizes
copies_view-waits = 다른 일을 끝내면 시작할게요
copies_view-paused = 작업이 일시 정지됐어요
copies_view-paused-note = 이 창을 닫고 위쪽의 ‘{ queue-go-on }’을 누르면 시작할게요.
copies_view-starts = 시작하는 중…
copies_view-waits-game = 게임을 닫으면 시작할게요
copies_view-copying = 세계를 복사하는 중: { $got } / { $all }
copies_view-copying-note = 이 창은 닫아도 돼요. 사본은 알아서 마저 만들어져요. 아직 게임을 열지 마세요. 열면 복사가 멈춰요.
copies_view-checking = 사본이 온전한지 확인하는 중
copies_view-putting = 세계를 되돌리는 중: { $got } / { $all }
copies_view-putting-note = 이 창은 닫아도 돼요. 세계는 알아서 돌아와요. 아직 게임을 열지 마세요. 열면 세계가 지금 그대로 남아요.

## The copies there are
copies_view-reading = 어떤 사본이 있는지 보는 중…
# A number stands after it.
copies_view-list = 이 세계의 사본
copies_view-none = 아직 없어요. 게임 안에서 만든 사본도 여기에 나와요.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] 오늘 { $time }
        [1] 어제 { $time }
       *[other] { $when }
    }
copies_view-broken = 파일이 망가졌거나 끝까지 저장되지 않았어요. 이 파일로는 되돌릴 수 없어요
copies_view-folder = 사본 파일 보기
# For a screen reader: which copy the button is of.
copies_view-folder-name = 사본 파일 보기: { $when }
copies_view-back = 되돌리기…
copies_view-back-name = 사본으로 세계 되돌리기: { $when }
copies_view-drop = 사본 지우기
copies_view-drop-name = 사본 지우기: { $when }
copies_view-note = 다른 세계의 것까지 사본 여러 개를 한 번에 지우려면 전체 목록을 쓰세요.
    .link = 목록 열기

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = 세계 ‘{ $world }’을(를) 사본으로 되돌릴까요?
copies_view-ask-now = 지금
copies_view-ask-then = 되돌린 뒤
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] 마지막 플레이: 오늘 { $time }
        [1] 마지막 플레이: 어제 { $time }
       *[other] 마지막 플레이: { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] 오늘 { $time } 모습
        [1] 어제 { $time } 모습
       *[other] { $when } 모습
    }
copies_view-ask-lost = { $when } 이후에 세계에서 한 일은 모두 사라져요. 새 건물, 아이템, 탐험한 땅 같은 것들이에요.
copies_view-ask-same = 세계는 그 뒤로 바뀌지 않았어요. 지금도 사본과 같아요.
copies_view-ask-backup = 지금 세계는 통째로 백업으로 가요. 마음이 바뀌면 ‘{ history-title }’에서 되돌리세요.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = 게임에 없는 세계
copies_view-ask-appears = 세계가 게임의 세계 목록에 다시 나타나요. 마음이 바뀌면 ‘{ history-title }’에서 취소하세요.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = 사본은 Minecraft { $mc } 버전의 것이고, 지금 게임은 { $now } 버전이에요. 이 세계는 { $mc }에서 여세요. 더 오래된 버전에서는 일부가 사라지거나 아예 열리지 않아요.
copies_view-ask-older = 사본은 Minecraft { $mc } 버전의 것이고, 지금 게임은 { $now } 버전이에요. 세계를 열면 게임이 { $now }에 맞게 바꿔요. 사본 자체는 바뀌지 않아요.
copies_view-ask-stays = 사본은 그대로 남아서 다시 쓸 수 있어요.
copies_view-ask-room = 디스크에 { $need }가 필요하고, { $free } 비어 있어요.
copies_view-ask-close = 그 전에 게임을 닫으세요.
copies_view-ask-go = 세계 되돌리기
