# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = 优化模组、电脑带得动的渲染距离，以及游戏内存。
speed-home = 游戏卡吗？我来告诉你哪些模组能让它变快，以及该改什么。
    .button = 让游戏变快

## The screen
speed-title = 游戏卡吗？
speed-about = 能让游戏跑得更快的东西：优化模组、拖慢它的东西、它把世界画到多远，以及它有多少内存。

speed-trouble = 拖慢游戏的东西
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine 和 { $with } 不能一起用：游戏可能启动不了，或者更卡。最好留下 { $with }。
    .button = 关闭 OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } 和 { $second } 做的是同一件事，会互相干扰。留一个就够了。
    .button = 关闭 { $second }
# $name: the shader pack.
speed-shaders = 光影“{ $name }”开着。很好看，但对显卡来说是最吃力的。如果游戏卡，试试关掉它。
    .button = 关闭光影

speed-mods = 优化模组
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] 只有知名模组。
       *[other] 只有几百万玩家都在用的知名模组。
    }已在 Modrinth 上确认：它们有适用于 { $game } 的版本。
speed-asking = 正在 Modrinth 上查看 { $game } 有哪些……
speed-no-loader = 模组要和模组加载器（Fabric、NeoForge 等）一起装。这个游戏版本没有加载器。
speed-offline = 没能询问 Modrinth。请检查网络。
    .button = 再试一次
speed-all-set = 对速度重要的模组都已经装好了。
# $names: the mods for speed that are here.
speed-already = 已经装了：{ $names }
speed-install = 安装
    .tip = 我会从 Modrinth 下载它和它需要的一切。可以在“{ history-title }”里去掉。
speed-turn-on = 启用
    .tip = 它已经在这儿了，只是被关掉了。我来启用它。
# $n: how many mods.
speed-install-all = 全部安装：{ $n }
    .tip = 我会从 Modrinth 下载它们和它们需要的一切。在“{ history-title }”里一个按钮就能全部恢复原样。

# What each mod does.
speed-mod-sodium = 画世界快得多。通常帧数提升最多。
speed-mod-embeddium = 画世界快得多。它是 Forge 和 NeoForge 版的 Sodium。
speed-mod-lithium = 让世界本身更快：生物、机关、物理。游戏内容不会变。
speed-mod-canary = 让世界本身更快：生物、机关、物理。它是 Forge 版的 Lithium。
speed-mod-ferritecore = 游戏需要的内存更少。
speed-mod-modernfix = 游戏启动更快，占用内存更少。
speed-mod-immediatelyfast = 更快地画出屏幕和菜单里的文字、图标和物品。
speed-mod-entityculling = 不画藏在墙后看不见的生物和箱子。
speed-mod-moreculling = 不画反正看不见的方块面，比如树叶里面。
speed-mod-dynamicfps = 游戏最小化或你在别的窗口时，几乎不占用电脑。
speed-mod-badoptimizations = 去掉天空、光照和手持地图等多余的计算。
speed-mod-c2me = 更快地生成和加载世界里的新地方。
speed-mod-scalablelux = 更快地计算光照，世界加载也更快。
speed-mod-slipstream = 更快地把画好的画面显示到 Mac 屏幕上。
speed-mod-gla = 让游戏用上 OpenGL 4.6，代替 Apple 较旧的 4.1：复杂的光影和 Voxy 这样的模组需要它。它的一部分代码没有公开。

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = 渲染距离
# $render, $sim: chunks now.
speed-distance-now = 现在：渲染距离 { $render } 个区块，模拟距离 { $sim } 个区块
speed-distance-about = 渲染距离是你能看到多远的世界。模拟距离是你周围多远的世界在“活动”：植物生长、生物走动。越小，电脑越轻松。
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = 这台电脑有 { $gb } GB 内存。渲染距离 { $render }、模拟距离 { $sim } 它带得动。
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] 渲染距离已经更小了，Modivi 不会把它调大。
       *[sim] 模拟距离已经更小了，Modivi 不会把它调大。
    }
speed-distance-ok = 对 { $gb } GB 内存的电脑来说正合适。
speed-distance-set = 设为 { $render } 和 { $sim }
    .tip = 雾会离得更近，但游戏会更快。可以在“{ history-title }”里撤销。
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = 内存不够时，游戏会一卡一卡的，或者崩溃：这时就多给它一些。如果已经够用，再多也不会让游戏变快。{ setup-memory-hint }
speed-no-file = 游戏还没有自己的设置。启动一次，这里就能改距离了。
speed-next-start = 游戏下次启动时才会用上这些改动。每一项都可以在“{ history-title }”里撤销。
