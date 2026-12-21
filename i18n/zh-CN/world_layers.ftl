# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = 地图颜色
world_layers-colors-blocks = 方块
    .tip = 从高处往下看的世界：草地、水、沙子、雪。
world_layers-colors-time = 玩家待过的地方
    .tip = 颜色越暖，玩家在这里待得越久。灰色的地方没人停留过。
world_layers-colors-age = 玩家最后一次来过
    .tip = 只显示玩家待过的地方：越亮越近，越暗越久（按游戏最后一次保存这个地方的日子）。没人停留的地方是灰色。
world_layers-colors-size = 磁盘空间
    .tip = 每个区块占用多少磁盘空间。最亮的最大。
world_layers-colors-edges = 没做完的边缘
    .tip = 橙色区块是游戏刚开始生成的，在世界边缘有人经过的地方。去掉它们不会丢失任何东西：有人来时，游戏会把它们做完。
world_layers-colors-biome = 生物群系
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = 在地图上显示
world_layers-layer-marks = 玩家
world_layers-layer-more-marks = 床、死亡地点和标记
world_layers-layer-opened = 打开过的箱子
    .tip = 玩家打开并拿空的箱子和木桶：这是他们来过这里的痕迹。右边的数字是它们所在的区块数。
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = 只显示高度 Y { $y } 上的
world_layers-layer-deep = 地下结构
    .tip = 废弃矿井、远古城市、要塞等地下的结构，用虚线表示。剖面模式下，不论开不开这个，都只显示那个高度上的结构。
world_layers-layer-spawners = 刷怪笼
    .tip = 深色的笼子：怪物出现的地方。地图放大时可以看到。
world_layers-layer-finds = { world-finds }
world_layers-more = 更多
    .tip = 不常用的：打开过的箱子、地下结构、刷怪笼。
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = 公平模式下隐藏
# The game's keys, as switches under «Ещё».
world_layers-f3 = 指针处详情（F3）
    .tip = 就像游戏的调试界面（F3）：显示指针处的方块坐标、区块、区域文件和生物群系。
world_layers-borders = 区块边界（F3+G）
    .tip = 就像游戏里的 F3+G：任何缩放下都显示区块网格和区域边框。
world_layers-in-chunks = 右边的数字是它们所在的区块数。
world_layers-closer = 放大地图才能看到
world_layers-legend-little = 很少
world_layers-legend-much = 很久
world_layers-legend-nobody = 没人停留过
world_layers-age-nobody = 这里还没有人停留过。
world_layers-legend-edge = 没做完的区块
world_layers-recent =
    { $days ->
        [7] 只看最近一周有人来过的地方
        [30] 只看最近一个月有人来过的地方
        [90] 只看最近 3 个月有人来过的地方
        [180] 只看最近半年有人来过的地方
        [365] 只看最近一年有人来过的地方
       *[all] 所有有人来过的地方
    }
    .tip = 往左拖，只看最近去过的地方。其余的会变成灰色。
world_layers-biome-line = { $name }：{ $n } 个区块
world_layers-biome-more = 还有 { $n } 种生物群系
world_layers-biome-less = 收起
world_layers-picture = 把地图存为图片（F2）
    .tip = 这个维度的整张地图，用现在选的颜色，存为图片放到“下载”文件夹。
world_layers-picture-saving = 正在保存图片……
world_layers-picture-saved = 图片在“下载”文件夹：{ $file }
world_layers-picture-none = 这里还没有可以保存的东西。
world_layers-picture-failed = 图片没能保存：{ $error }
world_layers-bare = 隐藏地图上的所有东西（F1）
    .tip = 像游戏里的 F1：地图上的东西全部隐藏，只剩地图。要恢复：按 F1、Esc 或地图角落的按钮。

## Under the pointer
world_layers-spawner = 刷怪笼，高度 { $y }
world_layers-group = { $name } 和另外 { $n } 个结构
world_layers-group-kind = { $name }：{ $n }
world_layers-group-other = 其他：{ $n }
world_layers-group-zoom = 点击即可放大地图，每个都会有自己的标记

world_layers-layer-traders = { world_things-group-traders }
    .tip = 会交易的村民和流浪商人。点击图标查看交易。
world_layers-layer-pets = 有名字的生物和宠物
    .tip = 用命名牌命名的和已驯服的生物
