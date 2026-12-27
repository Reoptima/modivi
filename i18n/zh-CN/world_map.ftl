# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }，z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = 用鼠标拖动地图，滚轮放大和缩小。点一下某个地方，就能看到那里有什么。
# The scale's line: $n blocks.
world_map-scale = { $n } 格

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = 图层
    .tip = 地图的颜色和要在上面显示的内容
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = 公平模式
    .on = 和生存模式一样的地图：只显示玩家能看到的地面和走近过的结构。其余都在雾里；不显示地下和刷怪笼，剖面只在下界。点击显示全部。
    .off = 让地图和生存模式一样：玩家看不到的地方用雾遮住，也隐藏地下、刷怪笼和没走近过的结构。
# Under the pointer, over land in fair play's fog.
world_map-fog = 雾中：玩家从没看到这么远
world_map-bare-back = 把所有东西放回地图上（F1 或 Esc）
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = 移动按钮
    .tip = 用按钮移动、转向、升降、拉近拉远，方便不便使用鼠标或键盘的人。没有这些按钮，鼠标和键盘也照样能用。
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = 提示
    .tip = 显示或隐藏下方的提示
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = 列表
    .tip = 玩家、标记、结构、珍贵的东西和玩家的痕迹
# For a screen reader: the map's name, and what is said after it.
world_map-map = 世界地图
    .tip = 方向键移动地图，加号和减号放大缩小，Home 回到玩家那里，M 打开 3D 视图。地图上的一切也都在“{ world_map-lists }”里。
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = 这个世界没有保存的地形，地图上没有可显示的内容。
    .old = 这个世界的地形以非常旧的游戏版本（1.2 之前）的格式保存，Modivi 无法绘制。
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = 前往玩家（Home）
    .none = 这个维度里没有玩家
world_map-whole = 整个世界
world_map-nearer = 放大（+）
world_map-farther = 缩小（-）
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = 地图向左移（左方向键）
world_map-up = 地图向上移（上方向键）
world_map-down = 地图向下移（下方向键）
world_map-right = 地图向右移（右方向键）

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = 高度
world_map-height-top = 地表
    .tip = 从上往下看地面，就像在天上看一样。
world_map-height-whole = 完整
    .tip = 显示整个下界，不切开。
world_map-height-slice = 剖面
    .tip = 显示这个高度以下的东西，就像 Xaero 小地图在洞穴里那样。
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = 3D 视图（M）：所选区块周围的区域（试用）
    .back = 返回地图（M 或 Esc）
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = 世界的一部分（3D）
    .tip = 方向键和 W A S D 移动，Q 和 E 旋转，R 和 F 倾斜，加号和减号拉近和拉远，C 拉近视角，M 或 Esc 返回地图。
# Along the view's bottom.
world_map-3d-hint = 拖动来移动，用右键拖动来旋转，滚轮拉近和拉远。C 拉近视角，M 返回地图。
world_map-3d-making = 正在搭建区域……
world_map-3d-empty = 这里没有保存的地形，没有可显示的内容。
world_map-3d-unsupported = 这台电脑的显卡无法显示 3D 视图。
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = 显示 { $n } × { $n } 区块的区域
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = 向左转（Q）
world_map-3d-right = 向右转（E）
world_map-3d-up = 从上面看（R）
world_map-3d-down = 从侧面看（F）
world_map-3d-move-left = 向左移动（左方向键或 A）
world_map-3d-move-ahead = 向前移动（上方向键或 W）
world_map-3d-move-back = 向后移动（下方向键或 S）
world_map-3d-move-right = 向右移动（右方向键或 D）
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = 距离
    .tip = 周围的地形在每个方向上大约能看到 { $n } 格。越近，显卡越轻松。
world_map-3d-reach-near = 近
world_map-3d-reach-middle = 中
world_map-3d-reach-far = 远
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = 环绕
    .tip = 相机围绕它看着的点转动
world_map-3d-fly = 飞行
    .tip = 像游戏里的旁观者一样自己飞：W A S D，空格上升，Shift 下降
# A tick while flying: off, one walks.
world_map-3d-through = 穿过方块
    .tip = 取消勾选（或按 N）就像创造模式一样飞行：墙会挡住你，按两次空格落地或起飞。
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = 3D 视图
    .tip = 天空和时间、精美画面、显示内容和质量。
world_map-3d-sky = 天空
world_map-3d-show = 显示
world_map-3d-quality = 质量
world_map-3d-own = 自定义
world_map-3d-parts = 范围和距离
world_map-3d-light-fancy = 开启精美画面时，光照始终开启。
world_map-3d-hour-strip = 拖动太阳选择时间。方向键每次移动一刻钟。
world_map-3d-saving = 省资源
    .tip = 更省内存，显卡负担更小：8 × 8 的范围，只有近处的地面。
world_map-3d-usual = 标准
    .tip = 16 × 16 的范围，全部远处的地面，其中近处由方块构成。
world_map-3d-full = 完整
    .tip = 和“标准”一样，方块地面能看得远得多。
world_map-3d-size = 区域
world_map-3d-fine = 远处的地形
    .tip = 周围 { $n } 格内用带纹理和树木的真实方块（0 表示只有颜色和高度）
world_map-3d-fine-plain = 简单
world_map-3d-fine-blocks = 方块
world_map-3d-fine-all = 方块，更远
world_map-3d-things = 生物和物品
    .tip = 动物、怪物、村民、盔甲架、展示框、画和地上的物品，都在游戏保存的位置。
world_map-3d-roof = 下界顶层
    .tip = 覆盖整个下界的基岩层，以及上面的东西。没有顶层时，可以从上方看到下面的洞穴。
world_map-3d-thing-baby = 幼年
world_map-3d-thing-tame = 已驯服
world_map-3d-thing-health = 生命值：{ $n }
world_map-3d-thing-wears = 穿戴：{ $list }
world_map-3d-thing-inside = 里面：{ $list }
world_map-3d-hour = 时间
    .tip = 只在这个视图里：世界本身不会改变。
world_map-3d-hour-plain = 始终明亮
world_map-3d-hour-world = 和世界一样
world_map-3d-hour-dawn = 日出
world_map-3d-hour-noon = 白天
world_map-3d-hour-dusk = 日落
world_map-3d-hour-night = 夜晚
world_map-3d-fancy = 精美画面
    .tip = 太阳的阴影、柔和的光、波浪和倒影、云、天气。显卡的负担会大很多，Modivi 也占用更多内存。
world_map-3d-fancy-none = 这台电脑的显卡无法显示精美画面。
world_map-3d-weather-clear = 晴
world_map-3d-weather-cloudy = 多云
world_map-3d-weather-rain = 雨
world_map-3d-weather-snow = 雪
world_map-3d-shoot = 不带按钮的画面，存到“下载”（F2）
world_map-3d-light = 像游戏里一样的光照
    .tip = 火把、熔岩和窗户按世界保存的样子发光。洞穴不会完全变黑。
world_map-3d-moving = 水、火、树叶和草会动
    .tip = 开启时显卡会一直工作。
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = 点击查看里面有什么
world_map-3d-chest-right = 右键查看里面有什么
world_map-3d-chest-player-click = 点击查看随身物品
world_map-3d-chest-player-right = 右键查看随身物品
world_map-3d-chest-none = 没能读取：这里没有可以打开的东西。
world_map-3d-chest-player = 玩家
world_map-3d-chest-worn = 已穿戴
world_map-3d-chest-hand = 副手
world_map-3d-chest-carried = 物品栏
world_map-3d-chest-ender = 末影箱
world_map-3d-chest-ender-of = 末影箱：{ $who }
world_map-3d-chest-more = 双手与其他
world_map-3d-chest-taken = 已用 { $n } / { $all } 格
world_map-3d-chest-hint = 角上的小方格表示里面有东西。点击打开，按 Esc 返回。
world_map-3d-chest-free = { $name }：空
world_map-3d-chest-look = { $name }（仅外观）
world_map-3d-chest-place = { $place ->
    [head] 头部
    [chest] 身体
    [legs] 腿部
    [feet] 脚部
   *[hand] 副手
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = 耐久度：{ $left } / { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }，{ $n } 格
world_map-3d-north = 朝北
world_map-3d-surface = 到地表
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }，朝{ $way ->
        [north] 北
        [east] 东
        [south] 南
       *[west] 西
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }，朝{ $way ->
        [north] 北
        [east] 东
        [south] 南
       *[west] 西
    }，每秒 { $speed } 格
# Buttons while flying.
world_map-3d-rise = 上升（空格）
world_map-3d-sink = 下降（Shift）
world_map-3d-faster = 更快（加号或滚轮）
world_map-3d-slower = 更慢（减号或滚轮）
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    点击视图后用鼠标环顾，Esc 松开。W A S D 飞行，空格和 Shift 上升和下降，Ctrl 加快，滚轮调速度，C 拉近视角，M 返回地图。{ $mode ->
        [through] 按 N 像创造模式一样在方块之间飞行。
       *[soars] 按两次空格行走，按 N 穿过方块。
    }
world_map-3d-walk-hint = 点击视图后用鼠标环顾，Esc 松开。W A S D 行走，空格跳跃，Ctrl 疾跑，Shift 潜行，C 拉近视角，M 返回地图。按两次空格飞行，按 N 穿过方块。
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = 已成熟
world_map-3d-grown = 已生长 { $n }%
world_map-3d-power = 信号：{ $n }/15
world_map-3d-honey = 蜂蜜：{ $n }/{ $all }
world_map-3d-zoom = 拉近视角（按住 C，滚轮调节）
world_map-3d-gate-none = 还没有人去过这个传送门通往的地方：{ $place }
world_map-3d-gate-click = 点击即可穿过传送门
world_map-3d-gate-right = 飞进去或点击右键即可穿过传送门
world_map-3d-live = 世界正在游戏中打开：游戏保存时画面会随之更新。
    .server = 服务器正在运行：它保存世界时画面会随之更新。
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } 在这里重生
world_map-3d-respawn-someone = 这里是某人的重生点（玩家名字未知）
world_map-3d-loot = 还没有人打开过：打开时游戏才会放入战利品。
world_map-3d-empty-inside = 里面是空的
world_map-3d-more = ……还有 { $n } 种
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } 个区块，{ $faces } 个面，{ $pictures } 个纹理，显卡上 { $size }，用时 { $ms } 毫秒

world_map-3d-trader-right = 右键查看交易
