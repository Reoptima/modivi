# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] 黒
        [cat-black] 白黒
        [cat-british_shorthair] ブリティッシュショートヘア
        [cat-calico] 三毛
        [cat-jellie] ジェリー
        [cat-persian] ペルシャ
        [cat-ragdoll] ラグドール
        [cat-red] 茶色
        [cat-siamese] シャム
        [cat-tabby] トラ柄
        [cat-white] 白
        [wolf-ashen] 灰色
        [wolf-black] 黒
        [wolf-chestnut] 栗色
        [wolf-pale] 淡い色
        [wolf-rusty] さび色
        [wolf-snowy] 雪の色
        [wolf-spotted] まだら
        [wolf-striped] しま模様
        [wolf-woods] 森
        [frog-cold] 寒帯
        [frog-temperate] 温帯
        [frog-warm] 熱帯
       *[other] { $name }
    }

## The tab

advancements-reading = ゲームとMODの進捗を読み込んでいます…
advancements-lost = ゲームのファイルが見つかりません。進捗の名前と条件はその中にあります。ゲームを一度起動してから、ワールドを開き直してください。
advancements-old = このバージョンのゲームには、まだこの形の進捗がありません。バージョン 1.12 で追加されました。
advancements-empty = このゲームには名前のある進捗がありません。
advancements-page-left = 残っているもの
advancements-page-days = 履歴
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = ワールドのまとめ…
    .tip = 思い出に、または友だちに見せるための画像です。このワールドの景色、数字、進捗が入ります。

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = 表示中の進捗：{ $name }
advancements-you = あなた
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = ほかのプレイヤー

## The tiles and the lists

advancements-all = すべて
advancements-of = { $n } / { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = ほか { $n } 個のMOD
advancements-rest = ほか { $n } 個
advancements-nearly = もう少しで達成
advancements-nearly-none = まだ何も始まっていません。上でゲームかMODを選ぶと、達成できるものがすべて見られます。
advancements-hidden = 隠された進捗：{ $n } 個。達成するとゲームに表示されます。
advancements-unknown = ほかに { $n } 個の進捗を達成していますが、名前がここにはありません。今はゲームに入っていないMODのものと思われます。

## One advancement

advancements-done = 達成済み
advancements-done-on = { $date }に達成
advancements-date = { $year }年{ $date }
advancements-not-yet = まだ
advancements-left = 残り { $n }
advancements-found = { $all } のうち { $n } 完了
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }。足りないもの：{ $names }
advancements-lacking = 足りないもの
advancements-any = どれか一つでよい
advancements-or = { $a } または { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } またはほか { $n } 個のどれか
advancements-show = 表示
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] まだ食べていません
        [beat] まだ倒していません
        [breed] まだ繁殖させていません
        [tame] まだ手なずけていません
        [get] まだ手に入れていません
        [make] まだ作っていません
        [put] まだ置いていません
       *[visit] まだ訪れていません
    }

## Where a biome is

advancements-land-way = { $dir ->
        [n] 北
        [ne] 北東
        [e] 東
        [se] 南東
        [s] 南
        [sw] 南西
        [w] 西
       *[nw] 北西
    }へ { $n } ブロック
advancements-land-here = すぐ近く
advancements-land-seen = 探索済みの土地にあります
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }：{ $way }
advancements-land-none = 探索済みの土地にはありません
advancements-land-under = 地下にあり、マップでは見えません
advancements-land-looking = マップで探しています…
advancements-fair = フェアプレイがオンです。プレイヤーが行ったことのある場所だけを探します。

## The days

advancements-days-none = 進捗を達成した日がここに表示されます。
advancements-day = 進捗 { $n } 個
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
        [1] 1月
        [2] 2月
        [3] 3月
        [4] 4月
        [5] 5月
        [6] 6月
        [7] 7月
        [8] 8月
        [9] 9月
        [10] 10月
        [11] 11月
       *[12] 12月
    }
advancements-month-year = { $year }年{ $month }
advancements-weekday = { $day ->
        [1] 月曜日
        [2] 火曜日
        [3] 水曜日
        [4] 木曜日
        [5] 金曜日
        [6] 土曜日
       *[7] 日曜日
    }
