study_view-name = 查看
    .tip = 尺子和框：两处之间隔着多少方块，框里有什么，矿石在哪里，什么在生长。
study_view-done = 完成
    .tip = 关闭尺子和框（Esc）
study_view-ruler = 尺子
study_view-frame = 框
study_view-hint = { $mode ->
        [fly] 把准星对准方块并点击或按 Enter，
       *[orbit] 点击方块，或指向它并按 Enter，
    }{ $what ->
        [ruler] { $step ->
            [second] 它就是尺子的第二个点。
           *[first] 它就是尺子的第一个点。
        }
       *[frame] { $step ->
            [second] 它就是框的第二个角。
           *[first] 它就是框的第一个角。
        }
    }{ $mode ->
        [fly] Esc 松开鼠标，再按一次 Esc 关闭。
       *[orbit] 按 Esc 关闭。
    }

study_view-said-point = 点：x { $x }，y { $y }，z { $z }
study_view-said-frame = 框 { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole }.{ $tenth }
    }
study_view-point = 点 { $n }：x { $x }，y { $y }，z { $z }
study_view-ruler-hint = 点击两个方块，尺子会显示它们之间的距离。
study_view-diff = 差值
study_view-with-ends = 含两端的方块数
study_view-along-x = x 方向（东–西）
study_view-along-y = y 方向（高度）
study_view-along-z = z 方向（南–北）
study_view-straight = 直线距离：{ $tenth ->
        [0] { $whole } 格
       *[other] { $whole }.{ $tenth } 格
    }
study_view-copy-points = 坐标
    .tip = 复制两个点的坐标
study_view-go-second = 前往第二个点
    .tip = 3D 视图会移到第二个点。
study_view-reset = 重置
study_view-copied = 已复制

study_view-frame-hint = 点击两个方块，它们就是框的角。框里的一切都会计数，岩石内部也算。
study_view-frame-second = 现在点击第二个角。
study_view-size = { $x } × { $y } × { $z }，共 { $cells } 格
study_view-sides = 各边
    .tip = 把框的每条边移动确切的方块数
study_view-new = 新框
    .tip = 去掉这个框，换一个
study_view-edge = 框不能再往外了：已加载的方块到那里为止。移动视角，或在“{ world_map-3d-looks }”中选择更大的区域。
study_view-reading = 正在清点框里的东西……
study_view-west = 西
study_view-east = 东
study_view-bottom = 下
study_view-top = 上
study_view-north = 北
study_view-south = 南
study_view-less = { $side }：少一格
study_view-more = { $side }：多一格
study_view-handle = { $side }：拖动以移动框的这条边

study_view-tab-blocks = 方块 · { $n }
study_view-tab-things = 物品 · { $n }
study_view-tab-ore = 矿石 · { $n }
study_view-tab-farm = 农场

study_view-row-read = { $name }：{ $n }
study_view-row-read-more = { $name }：{ $n }（{ $more }）
study_view-stacks = { $rest ->
        [0] { $stacks } 组
       *[other] { $stacks } 组又 { $rest } 个
    }
study_view-copy-list = 复制为列表
    .tip = 复制列表，以便粘贴到笔记或聊天中

study_view-total = 共 { $n } 个方块：{ $slots } 个格子{ $fits ->
        [1] ，物品栏装得下。
       *[0] ，相当于 { $boxes } 个潜影盒。
    }
study_view-blocks-note = 按游戏的方式计数：门和床占两格算一个，双层台阶算两个台阶。空气、水和熔岩不计。

study_view-holders = 框里有 { $n } 个容器
study_view-things-note = 包括潜影盒里的东西。点击物品，框会显示它在哪里。

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = 最多在 { $at }
study_view-ore-by-height = { $name }按高度
study_view-ore-deep = 其中在深板岩中：{ $n }
study_view-ore-all = 显示所有矿石
study_view-ore-note = 框里只显示矿石。点击一种矿石，就只留下它，下面会显示它在各个高度有多少。

study_view-mobs = 动物和生物
study_view-young = 幼崽 { $n }
study_view-crops = 作物
study_view-ripe = 已成熟 { $n }
study_view-farm-note = 已成熟就是现在可以收获。

study_view-saved = 一切都是世界最后一次保存时的样子。
