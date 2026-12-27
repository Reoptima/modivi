# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = 世界回顾
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }，{ $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }，{ $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $year }年{ $from }至{ $to }
       *[no] { $since }年{ $from }至{ $year }年{ $to }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $mods ->
        [yes] 个进度（含模组）
       *[no] 个进度已达成
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] 游戏时长（分钟）
           *[hours] 游戏时长（小时）
        }
        [way] 移动距离
        [foot] 步行
        [swum] 游泳
        [elytra] 鞘翅滑行
        [horse] 骑马
        [boat] 坐船
        [rail] 坐矿车
        [mined] 挖掘的方块
        [diamonds] 挖掘的钻石矿石
        [mobs] 击败的生物
        [deaths] 死亡次数
        [jumps] 跳跃次数
        [bred] 繁殖的动物
        [fish] 钓到的鱼
        [trades] 村民交易次数
       *[slept] 床上入眠次数
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } 千米
recap-m = { $n } 米
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] 分钟游戏时长
           *[hours] 小时游戏时长
        }
        [way] { $unit ->
            [km] 千米路程
           *[m] 米路程
        }
        [foot] { $unit ->
            [km] 千米步行
           *[m] 米步行
        }
        [swum] { $unit ->
            [km] 千米游泳
           *[m] 米游泳
        }
        [elytra] { $unit ->
            [km] 千米鞘翅滑行
           *[m] 米鞘翅滑行
        }
        [horse] { $unit ->
            [km] 千米骑马
           *[m] 米骑马
        }
        [boat] { $unit ->
            [km] 千米坐船
           *[m] 米坐船
        }
        [rail] { $unit ->
            [km] 千米坐矿车
           *[m] 米坐矿车
        }
        [mined] 个挖掘的方块
        [diamonds] 块钻石矿石
        [mobs] 个击败的生物
        [deaths] 次死亡
        [jumps] 次跳跃
        [bred] 只繁殖的动物
        [fish] 条钓到的鱼
        [trades] 次村民交易
       *[slept] 次在床上入眠
    }

## The window: what is on the picture

recap-numbers = 数字
recap-numbers-none = 游戏还没有为这位玩家统计任何数据。在世界里玩几分钟后就会有数字。
recap-feats-none = 这位玩家还没有达成进度。
# Over the list. $most: no more find room on the picture.
recap-picked = 已选 { $n } 个，最多 { $most } 个
recap-picked-all = 已选 { $most } 个，放不下更多了
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = 背景
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] 家
        [start] 出生点
        [loved] 最喜欢的地方
        [last] 最后的地方
       *[map] 地图
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] 在你的床边
           *[no] 在玩家的床边
        }
        [start] 世界开始的地方
        [last] { $you ->
            [yes] 你离开世界的地方
           *[no] 玩家离开世界的地方
        }
        [map-home] 从上方看家的周围
       *[map] 从上方看
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] 你待得最久的地方
       *[no] 大家待得最久的地方
    }
recap-own = 自己选景……
recap-own-about = 打开世界，找一处景色
recap-shot = 游戏截图……
recap-shot-about = 用 F2 键拍的
# The same place from another side.
recap-other = 换个角度
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] 日出
        [day] 白天
        [dusk] 日落
       *[night] 夜晚
    }
# For a screen reader: the button above.
recap-hour-is = 时间：{ $hour }
recap-looking = 正在寻找好看的景色……
recap-drawing = 正在绘制景色……
recap-no-3d = 显卡无法用 3D 绘制这个世界，背景可以用地图或游戏截图。
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = 无法打开这张截图：{ $error }
recap-shot-kind = 这不是 PNG 或 JPG 图片
recap-shot-big = 图片太大了
# The title of the system's window that picks a file.
recap-shot-pick = 游戏截图

## Finding a view oneself, in the world's 3D map

recap-own-hint = 找一处你喜欢的景色。框里的内容会出现在图片上。
recap-own-take = 就用这个景色
recap-own-leave = 不选，返回

## Done with it

recap-copy = 复制
recap-copied = 图片已复制，可以粘贴到聊天里。
recap-save = 保存图片
# $file: the picture's name.
recap-saved = 图片在“下载”文件夹：{ $file }
recap-save-failed = 无法保存图片：{ $error }
recap-show = 在文件夹中显示
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = 图片。{ $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = 世界回顾
