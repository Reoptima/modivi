# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] 검은색
        [cat-black] 턱시도
        [cat-british_shorthair] 브리티시 쇼트헤어
        [cat-calico] 삼색
        [cat-jellie] 젤리
        [cat-persian] 페르시안
        [cat-ragdoll] 랙돌
        [cat-red] 붉은색
        [cat-siamese] 샴
        [cat-tabby] 줄무늬
        [cat-white] 흰색
        [wolf-ashen] 잿빛
        [wolf-black] 검은색
        [wolf-chestnut] 밤색
        [wolf-pale] 옅은 색
        [wolf-rusty] 녹슨 색
        [wolf-snowy] 눈처럼 흰색
        [wolf-spotted] 점박이
        [wolf-striped] 줄무늬
        [wolf-woods] 숲
        [frog-cold] 한대
        [frog-temperate] 온대
        [frog-warm] 열대
       *[other] { $name }
    }

## The tab

advancements-reading = 게임과 모드의 발전 과제를 읽는 중…
advancements-lost = 게임 파일을 찾지 못했어요. 발전 과제의 이름과 조건이 그 안에 있어요. 게임을 한 번 실행한 뒤 세계를 다시 열어 주세요.
advancements-old = 이 버전의 게임에는 아직 이런 발전 과제가 없어요. 1.12 버전에서 생겼어요.
advancements-empty = 이 게임에는 이름이 있는 발전 과제가 없어요.
advancements-page-left = 남은 것
advancements-page-days = 기록
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = 세계 돌아보기…
    .tip = 간직하거나 친구에게 보여 줄 그림이에요. 이 세계의 풍경, 숫자, 발전 과제가 들어가요.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = 보고 있는 발전 과제: { $name }
advancements-you = 나
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = 다른 플레이어

## The tiles and the lists

advancements-all = 모두 함께
advancements-of = { $all }개 중 { $n }개
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = 모드 { $n }개 더
advancements-rest = { $n }개 더
advancements-nearly = 거의 다 됨
advancements-nearly-none = 아직 시작한 것이 없어요. 위에서 게임이나 모드를 고르면 달성할 수 있는 것이 모두 보여요.
advancements-hidden = 숨겨진 발전 과제: { $n }개. 달성하면 게임이 보여 줘요.
advancements-unknown = 발전 과제 { $n }개를 더 달성했지만 여기에는 이름이 없어요. 지금 게임에 없는 모드의 것 같아요.

## One advancement

advancements-done = 달성함
advancements-done-on = { $date }에 달성
advancements-date = { $year }년 { $date }
advancements-not-yet = 아직
advancements-left = { $n }개 남음
advancements-found = { $all }개 중 { $n }개 완료
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. 부족한 것: { $names }
advancements-lacking = 부족한 것
advancements-any = 이 중 하나면 돼요
advancements-or = { $a } 또는 { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } 또는 다른 { $n }개 중 하나
advancements-show = 보기
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] 먹어야 해요
        [beat] 물리쳐야 해요
        [breed] 번식시켜야 해요
        [tame] 길들여야 해요
        [get] 구해야 해요
        [make] 만들어야 해요
        [put] 설치해야 해요
       *[visit] 가 봐야 해요
    }

## Where a biome is

advancements-land-way = { $dir ->
        [n] 북쪽
        [ne] 북동쪽
        [e] 동쪽
        [se] 남동쪽
        [s] 남쪽
        [sw] 남서쪽
        [w] 서쪽
       *[nw] 북서쪽
    }으로 { $n }블록
advancements-land-here = 바로 근처
advancements-land-seen = 탐험한 땅에 있어요
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = 탐험한 땅에는 없어요
advancements-land-under = 땅속이라 지도에 보이지 않아요
advancements-land-looking = 지도에서 찾는 중…
advancements-fair = 페어 플레이가 켜져 있어요. 플레이어가 가 본 곳에서만 찾아요.

## The days

advancements-days-none = 발전 과제를 달성한 날이 여기에 나타나요.
advancements-day = 발전 과제 { $n }개
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] 1월
        [2] 2월
        [3] 3월
        [4] 4월
        [5] 5월
        [6] 6월
        [7] 7월
        [8] 8월
        [9] 9월
        [10] 10월
        [11] 11월
       *[12] 12월
    }
advancements-month-year = { $year }년 { $month }
advancements-weekday = { $day ->
        [1] 월요일
        [2] 화요일
        [3] 수요일
        [4] 목요일
        [5] 금요일
        [6] 토요일
       *[7] 일요일
    }
