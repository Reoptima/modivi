# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = 세계 돌아보기
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $year }년 { $from } ~ { $to }
       *[no] { $since }년 { $from } ~ { $year }년 { $to }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $mods ->
        [yes] 개 발전 과제 달성(모드 포함)
       *[no] 개 발전 과제 달성
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] 세계에서 보낸 시간(분)
           *[hours] 세계에서 보낸 시간
        }
        [way] 이동한 거리
        [foot] 걸어서
        [swum] 헤엄쳐서
        [elytra] 겉날개로
        [horse] 말을 타고
        [boat] 보트로
        [rail] 광산 수레로
        [mined] 캔 블록
        [diamonds] 캔 다이아몬드 광석
        [mobs] 처치한 몹
        [deaths] 죽은 횟수
        [jumps] 점프 횟수
        [bred] 교배한 동물
        [fish] 낚은 물고기
        [trades] 주민과 거래한 횟수
       *[slept] 침대에서 잔 횟수
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n }km
recap-m = { $n }m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] 분 플레이
           *[hours] 시간 플레이
        }
        [way] { $unit ->
            [km] km 이동
           *[m] m 이동
        }
        [foot] { $unit ->
            [km] km 걷기
           *[m] m 걷기
        }
        [swum] { $unit ->
            [km] km 수영
           *[m] m 수영
        }
        [elytra] { $unit ->
            [km] km 겉날개 비행
           *[m] m 겉날개 비행
        }
        [horse] { $unit ->
            [km] km 말타기
           *[m] m 말타기
        }
        [boat] { $unit ->
            [km] km 보트 이동
           *[m] m 보트 이동
        }
        [rail] { $unit ->
            [km] km 광산 수레 이동
           *[m] m 광산 수레 이동
        }
        [mined] 개 블록 채굴
        [diamonds] 개 다이아몬드 광석 채굴
        [mobs] 마리 몹 처치
        [deaths] 번 죽음
        [jumps] 번 점프
        [bred] 마리 동물 교배
        [fish] 마리 물고기 낚음
        [trades] 번 주민과 거래
       *[slept] 번 침대에서 잠
    }

## The window: what is on the picture

recap-numbers = 숫자
recap-numbers-none = 게임이 이 플레이어의 기록을 아직 세지 않았어요. 세계에서 몇 분 지내면 숫자가 나와요.
recap-feats-none = 이 플레이어는 아직 달성한 발전 과제가 없어요.
# Over the list. $most: no more find room on the picture.
recap-picked = { $most }개 중 { $n }개 선택
recap-picked-all = { $most }개 중 { $most }개 선택, 더는 들어가지 않아요
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = 배경
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] 집
        [start] 스폰 지점
        [loved] 가장 좋아한 곳
        [last] 마지막 장소
       *[map] 지도
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] 내 침대 옆
           *[no] 플레이어의 침대 옆
        }
        [start] 세계가 시작되는 곳
        [last] { $you ->
            [yes] 세계에서 나온 곳
           *[no] 플레이어가 세계에서 나온 곳
        }
        [map-home] 위에서 본 집 주변
       *[map] 위에서 본 모습
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] 가장 오래 머문 곳
       *[no] 모두가 가장 오래 머문 곳
    }
recap-own = 직접 고르기…
recap-own-about = 세계를 열고 풍경 찾기
recap-shot = 게임 스크린샷…
recap-shot-about = F2 키로 찍은 것
# The same place from another side.
recap-other = 다른 각도
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] 해돋이
        [day] 낮
        [dusk] 해넘이
       *[night] 밤
    }
# For a screen reader: the button above.
recap-hour-is = 시간대: { $hour }
recap-looking = 멋진 풍경을 찾는 중…
recap-drawing = 풍경을 그리는 중…
recap-no-3d = 그래픽 카드가 이 세계를 3D로 그릴 수 없어요. 배경으로 지도나 게임 스크린샷을 쓸 수 있어요.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = 이 스크린샷을 열지 못했어요: { $error }
recap-shot-kind = PNG나 JPG 이미지가 아니에요
recap-shot-big = 이미지가 너무 커요
# The title of the system's window that picks a file.
recap-shot-pick = 게임 스크린샷

## Finding a view oneself, in the world's 3D map

recap-own-hint = 마음에 드는 풍경을 찾으세요. 틀 안에 있는 것이 이미지에 들어가요.
recap-own-take = 이 풍경으로 하기
recap-own-leave = 고르지 않고 돌아가기

## Done with it

recap-copy = 복사
recap-copied = 이미지를 복사했어요. 채팅에 붙여 넣을 수 있어요.
recap-save = 이미지 저장
# $file: the picture's name.
recap-saved = 이미지는 ‘다운로드’에 있어요: { $file }
recap-save-failed = 이미지를 저장하지 못했어요: { $error }
recap-show = 폴더에서 보기
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = 이미지. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = 세계 돌아보기
