# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] 黑色
        [cat-black] 黑白
        [cat-british_shorthair] 英国短毛猫
        [cat-calico] 三花猫
        [cat-jellie] Jellie
        [cat-persian] 波斯猫
        [cat-ragdoll] 布偶猫
        [cat-red] 橘色
        [cat-siamese] 暹罗猫
        [cat-tabby] 虎斑猫
        [cat-white] 白色
        [wolf-ashen] 灰色
        [wolf-black] 黑色
        [wolf-chestnut] 栗色
        [wolf-pale] 苍白
        [wolf-rusty] 锈色
        [wolf-snowy] 雪白
        [wolf-spotted] 斑点
        [wolf-striped] 条纹
        [wolf-woods] 森林
        [frog-cold] 寒冷
        [frog-temperate] 温和
        [frog-warm] 温暖
       *[other] { $name }
    }

## The tab

advancements-reading = 正在读取游戏和模组的进度……
advancements-lost = 找不到游戏文件，而进度的名称和条件都在里面。请启动一次游戏，再重新打开这个世界。
advancements-old = 这个版本的游戏还没有这种进度：它们从 1.12 版本开始出现。
advancements-empty = 这个游戏里没有带名称的进度。
advancements-page-left = 还剩什么
advancements-page-days = 历史
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = 世界回顾……
    .tip = 一张留作纪念或给朋友看的图片：这个世界的景色、数字和进度。

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = 正在查看的玩家：{ $name }
advancements-you = 这是你
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = 其他玩家

## The tiles and the lists

advancements-all = 全部
advancements-of = { $n } / { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = 还有 { $n } 个模组
advancements-rest = 还有 { $n } 个
advancements-nearly = 快完成了
advancements-nearly-none = 还没有开始任何进度。在上面选择游戏或模组，就能看到所有可以达成的进度。
advancements-hidden = 隐藏的进度：{ $n } 个。达成后游戏才会显示。
advancements-unknown = 还有 { $n } 个进度已达成，但这里没有它们的名称：可能来自现在不在游戏里的模组。

## One advancement

advancements-done = 已达成
advancements-done-on = { $date }达成
advancements-date = { $year }年{ $date }
advancements-not-yet = 还没有
advancements-left = 还剩 { $n } 个
advancements-found = 已完成 { $n } / { $all }
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }。还缺：{ $names }
advancements-lacking = 还缺什么
advancements-any = 任选其一即可
advancements-or = { $a } 或 { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } 或另外 { $n } 个中的任意一个
advancements-show = 显示
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] 还没吃过
        [beat] 还没打败
        [breed] 还没繁殖过
        [tame] 还没驯服
        [get] 还没得到
        [make] 还没制作
        [put] 还没放置
       *[visit] 还没去过
    }

## Where a biome is

advancements-land-way = 向{ $dir ->
        [n] 北
        [ne] 东北
        [e] 东
        [se] 东南
        [s] 南
        [sw] 西南
        [w] 西
       *[nw] 西北
    } { $n } 格
advancements-land-here = 就在附近
advancements-land-seen = 已探索的土地上有
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }：{ $way }
advancements-land-none = 已探索的土地上没有
advancements-land-under = 在地下，地图上看不到
advancements-land-looking = 正在地图上寻找……
advancements-fair = 公平模式已开启：只在玩家去过的地方寻找。

## The days

advancements-days-none = 达成进度的日子会显示在这里。
advancements-day = { $n } 个进度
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
        [1] 星期一
        [2] 星期二
        [3] 星期三
        [4] 星期四
        [5] 星期五
        [6] 星期六
       *[7] 星期日
    }
