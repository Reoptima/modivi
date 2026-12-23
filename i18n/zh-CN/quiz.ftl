# src/launcher/quiz.rs 和 quiz_view.rs 的文字。说明在俄语文件里。

quiz-title = 挑选模组
quiz-about = 回答几个问题，Modivi 就会按你的玩法挑选模组。只装还没有的。
quiz-step = 第 { $n } 步，共 2 步：{ $name }
quiz-step-loader = 加载器
quiz-step-wishes = 游戏里想要什么
quiz-next = 下一步

quiz-loader-question = 装哪个模组加载器？
quiz-loader-about = 加载器负责运行模组。每个模组都是为自己的加载器做的，所以选哪个加载器，决定了能装哪些模组。
quiz-mod-first = “{ $name }”需要模组加载器，而这个游戏还没有。先在这里装好加载器，再回到“{ main-nav-catalog }”装这个模组。
quiz-recommended = 推荐
quiz-count = Modrinth 上适用于 Minecraft { $mc } 的模组：{ $count } 个。
quiz-count-most = Modrinth 上适用于 Minecraft { $mc } 的模组最多：{ $count } 个。
quiz-site = { $site } 网站
quiz-fabric-first = 游戏出新版本时，它通常最先跟上：在新版本发布当天或更早。
quiz-fabric-modivi = Modivi 会连同 Fabric API 自己装好它，也能同样移除：在“{ history-title }”里只算一条记录。
quiz-fabric-guide = 怎么安装、去哪里找模组
quiz-neoforge-old = NeoForge 的模组最多的是 Minecraft 1.21.1：{ $count } 个。
quiz-neoforge-big = 很多关于科技和魔法的大型模组是为它和 Forge 做的，比如 Create、Mekanism、Applied Energistics 2。它们跟上游戏新版本通常更晚。
quiz-neoforge-how = 要用 NeoForge 官网上自己的安装程序来装。装好后，Modivi 会发现它，并回到这些问题。
quiz-quilt = 从 Fabric 分出来的加载器：能运行大多数 Fabric 模组，模组从它这里使用 Fabric API。这个加载器从 2022 年起一直是测试版；Quilt 在 2025 年 12 月停掉了自己的库 QSL。Modivi 会自己装好它。
quiz-forge = 2023 年 NeoForge 从它分了出去。主要用于较旧的整合包。要用官网上自己的安装程序来装。
quiz-forge-old = Forge 的模组最多的是 Minecraft 1.20.1：{ $count } 个。
quiz-more-loaders = 另外两个加载器：Quilt 和 Forge
quiz-no-numbers = 现在查不到每个加载器有多少模组：Modrinth 没有回应。
quiz-loader-bar = 加载器：{ $loader }

quiz-with = 会和别人一起玩吗？
    .hint = 如果只玩单人游戏，什么都不用勾。
quiz-host = 开给朋友的世界
    .text = 就是游戏里的“对局域网开放”按钮：朋友通过附近的 Wi-Fi 或互联网进来。
quiz-server = 在服务器上
    .text = “多人游戏”里的服务器。有些模组只有服务器上也装了才能用。
quiz-what = 想加些什么？
    .hint = 可以多选。
quiz-faster = 更流畅
    .text = 帧数更高，游戏更流畅。
quiz-prettier = 更好看
    .text = 光影：光线、阴影、水面和天空。
quiz-handier = 更方便
    .text = 地图、配方、提示、物品栏。
quiz-new = 游戏新内容
    .text = 生物、方块、冒险。你的世界会开始依赖这些模组。

quiz-list = 要装的内容
quiz-group = { $wish }：{ $all } 个里装 { $n } 个 — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }：{ $all } 个里装 { $n } 个
quiz-group-none = { $wish }：没有要装的
quiz-looking = 正在查看 Minecraft { $mc } 有哪些新版……
quiz-looking-new = 正在查看哪个游戏版本合适，以及它有哪些模组……
quiz-other-game = Minecraft { $shown } 没有带 Fabric API 的 { $loader }，所以会装到 Minecraft { $mc }。
quiz-failed = 没能询问 Modrinth：{ $error }
quiz-is-off = 已经有了，但被关掉了：我会打开它
quiz-taken = 已经有了：{ $name }
quiz-refused = 和“{ $name }”不兼容
quiz-not-out = 还没有 { $mc } 的版本
quiz-unasked = 没能从 Modrinth 查到
quiz-needs-shaders = 需要 Iris：没有它，光影显示不出来
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = “{ $name }”是什么：介绍和图片
quiz-none-out = 这一组的模组还没有出 { $loader } { $mc } 的版本。
quiz-speed-page = 还能做什么：“{ speed-title }”
quiz-already = 已经有了：{ $names }
quiz-who-host = 只有你需要
    .tip = 朋友不用装：他们不装这个模组也能进来。
quiz-who-all = 大家都要装
    .tip = 只有一起玩的每个人和服务器都装了才能用。
quiz-server-about = 提速、地图和配方模组，任何服务器都允许。加新方块的模组必须和服务器上的一样，服务器检查会告诉你是哪些。
quiz-new-about = 这类模组有成千上万个，最好自己挑。“{ main-nav-catalog }”里有“{ ui-category-adventure }”“{ ui-category-mobs }”“{ ui-category-worldgen }”和“{ ui-category-decoration }”等分类。
quiz-new-find = 打开“{ main-nav-catalog }”
quiz-api = 还有 Fabric API：几乎所有 Fabric 模组都需要的基础。
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = 基础
quiz-api-row = 几乎所有 Fabric 模组都需要它：没有它，很多模组无法启动。
quiz-nothing-asked = 勾选你想在游戏里要的内容。

quiz-mod-iris = 显示光影，和 Sodium 一起工作。
quiz-mod-oculus = 在装了 Forge 的游戏里显示光影。
quiz-mod-complementary = 光影：柔和的光、阴影、水面和云。装好就开启；可以在“{ pages-tab-shaders }”列表里关掉。
quiz-mod-lights = 拿在手里的火把也能照亮周围，不只是放下的火把。
quiz-mod-minimap = 屏幕角落的小地图。
quiz-mod-worldmap = 你探索过的所有地方的大地图。
quiz-mod-jei = 所有物品的配方：什么用什么合成。
quiz-mod-jade = 屏幕上方的提示：面前是什么方块或生物。
quiz-mod-appleskin = 显示食物能填饱多少。
quiz-mod-mousetweaks = 用鼠标和滚轮更快地在物品栏里搬东西。
quiz-mod-zoomify = 像望远镜一样放大，一个键就行。
quiz-mod-e4mc = 给你的世界一个地址，朋友能通过互联网进来，不用设置路由器。连接要经过模组作者的服务器。
quiz-mod-voice = 和在你世界里玩的人语音聊天。适用于通过附近 Wi-Fi 对局域网开放的世界；语音不能通过 e4mc。默认不勾：想用语音聊天就勾上。
quiz-server-jei = 在服务器上，只有服务器也装了 JEI 才能看到配方。
quiz-server-minimap = 有些服务器不允许在地图上显示其他玩家和生物。

quiz-bar-first = 先装 { $loader }
quiz-by-hand = 从 { $loader } 官网下载安装程序，打开它，选{ common-install-client }并确认。安装程序是一个 .jar 文件；如果打不开，说明电脑上没有 Java，那样还是选 Fabric 更简单。加载器装好后，Modivi 会发现它并打开这个列表。
quiz-pick-fabric = 选择 Fabric

quiz-bar = 适用于 { $loader } 和 Minecraft { $mc } 的 { $n } 个模组
quiz-install = 安装 { $n } 个模组
    .tip = 全部装好后在“{ history-title }”里只算一条记录，也能同样恢复。
quiz-bar-none = 勾选的内容都已经有了
quiz-see-list = 查看列表

quiz-after = 装好之后
    .catalog = 找更多模组
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = 这些组里的模组不会添加新的方块或物品，所以你的世界不依赖它们：以后哪个都能关掉。如果有不喜欢的地方，所有改动都可以在“{ history-title }”里恢复。
quiz-ask-check = 装上这些模组后，游戏可能启动不了

quiz-other-no-loader = 这个实例没有模组加载器。加载器由 { $launcher } 来装：在这个实例的设置里，或者新建一个带 Fabric 的实例。装好后回到这里，Modivi 会帮你挑模组。
quiz-has-loader = 加载器：{ $loader } { $version }，Minecraft { $mc }。
quiz-loader-there = 加载器要在 { $launcher } 的实例设置里改。

quiz-offer = 再挑些模组吗？
    .text = 回答几个问题，Modivi 会推荐提速、好看、方便以及和朋友一起玩的模组。只装还没有的。
    .later = 以后再说
    .never = 不再询问

quiz-ask-new = 开始玩模组吗？
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = 安装 { $n } 个模组吗？
quiz-ok = 安装
quiz-ask-what = Modivi 会为 Minecraft { $mc } 安装 { $loader } { $version }，并在启动器里添加配置“{ $name }”。启动器会自己选中它。
quiz-ask-download = 游戏 { $mc } 本身会在你在启动器里点“{ starter-play }”时由启动器下载，所以第一次启动会比平时慢。
quiz-ask-close = 请先关掉 Minecraft 启动器：开着的启动器看不到新配置。
quiz-ask-open = Minecraft 启动器现在是开着的。请关掉它，然后点“{ quiz-ok }”。
quiz-mod-menu = 游戏菜单里会多一个“模组”按钮，能看到所有模组和它们的设置。
