pages-remove = 移除

pages-switch-on = 启用
    .tip = 重新启用。文件哪儿也没去，它会再次起作用。

pages-switch-off = 关闭
    .tip = 关闭但不删除文件。想再打开，还是用这个开关。

pages-other-versions = 其他版本

pages-update = 更新{ $tag }

pages-new-version-tip = 新版本：{ $version }

pages-try-off-tip = 只关闭，不删除。如果不再崩溃，就是它的问题。想再启用，点一下按钮。

pages-pill-off = 已关闭

pages-pill-gone = Modrinth 上已下架

pages-pill-unknown = 不是来自 Modrinth

pages-opens-in-browser = 会在浏览器里打开

pages-tab-mods = 模组

pages-tab-mods-about = 模组给游戏添加新东西。点一个模组，就会打开它的页面，有图片和介绍。

pages-tab-libraries = 前置库

pages-tab-libraries-about = 前置库：它们自己不添加什么，但没有它们，别的模组就不能用。

pages-tab-packs = 资源包

pages-tab-packs-about = 改变图片和声音。游戏里正在用的，右边的开关是绿色的。

pages-tab-shaders = 光影

pages-tab-shaders-about = 带来漂亮的光和影（需要 Iris 模组）。同一时间只能开一个。

pages-tab-datapacks = 数据包

pages-tab-datapacks-about = 它们保存在世界里——每个世界各有各的。要在游戏里启用（创建世界时选择，或者用 /datapack 命令）。

pages-tab-crashes-about = 我来分析崩溃报告：什么坏了，哪些模组有关，可以试试什么。相同的崩溃会放在一起。

pages-tab-upgrade = 游戏新版本

pages-tab-upgrade-about = 打算升级 Minecraft 吗？提前看看哪些模组已经有了新版本——准备好以后，一个按钮就能换过去。

pages-state-errors = 游戏可能打不开

pages-state-errors-text = 发现了 { $n } 个问题。{ $how ->
        [all] 每个问题右边都有按钮——一点就修好。
        [off] 每个问题右边都有按钮。Modivi 自己修不了的，按钮会把它关掉：模组留在原处，之后可以重新打开。
       *[some] 右边有按钮的，一点就修好；其他问题怎么办，问题里写着。
    }

pages-state-crashed = 游戏最近崩溃过

pages-state-crashed-text = 去“崩溃”里看看：那里有分析——什么坏了，哪些模组有关，可以试试什么。

pages-state-warns = 有些地方可以改一改

pages-state-warns-text = { $how ->
        [some] 游戏多半能打开，但有些东西最好改一改。
       *[other] 游戏多半能打开，但有些东西最好改一改：下面每个问题都有按钮。
    }
pages-off-tip = 这个 Modivi 自己修不了。模组会被关闭，文件留在原处：在“{ main-nav-build }”里用它的开关可以重新打开。
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }

pages-state-missing = 未找到游戏
pages-state-missing-text = 请在启动器中选择一个 Minecraft 版本，至少启动一次。
pages-state-ok = 游戏已经准备好了

pages-state-ok-text = 游戏应该可以顺利打开。
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = 将启动普通的 Minecraft：模组会留在文件夹里，但不会生效。
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = 没有损坏的文件。Modivi 不知道 Minecraft 1.12 及更早版本的模组缺少什么：模组自己不一定会写明。

pages-home-play = 开始游戏

pages-home-play-anyway = 还是开始游戏

pages-home-fix-all = 全部修好
    .tip = 应用可用的修复，跳过已固定的模组和已在队列中的更改。
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = 修好

pages-home-crash-look = 分析崩溃

pages-home-todo = 要做的事

pages-home-crash = 游戏在 { $when } 崩溃了
    .text = 分析已经准备好了：什么坏了，可以试试什么。
    .button = 去分析

pages-ups-new = 出了 { $n } 个新版本
    .text = 更新前我会检查哪些能和其他模组一起用。
    .button = 检查并更新
pages-ups-can = { $kind ->
        [mods] 可以更新 { $n } 个模组
        [packs] 可以更新 { $n } 个资源包
        [shaders] 可以更新 { $n } 个光影
        [datapacks] 可以更新 { $n } 个数据包
       *[files] 可以更新 { $n } 个文件
    }
    .text = { $held ->
        [0] 不是必须的。更新前我会先告诉你有什么新内容。
       *[other] 还有 { $held } 个新版本暂时不能和其他模组一起用。
    }
    .button = 更新（{ $n }）
pages-ups-held = 暂时不合适的新版本：{ $n } 个
    .text = 它们不能和你的其他模组一起用。出了新的，我会再检查。
    .button = 为什么？
    .tip = 我会告诉你是哪些模组妨碍了，以及可以怎么办
pages-ups-look = 看看
pages-held = 新版本暂时不合适
    .tip = { $version } 版不能和你的其他模组一起用。点一下，我告诉你为什么。
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = 已选 { $all } 个更新中的 { $n } 个
    .text = 更新前我会告诉你有什么新内容。
    .button = 更新所选（{ $n }）

pages-home-worlds = 你的世界
    .about = 每个世界都记得它需要哪些模组
    .folder = 世界文件夹：“{ $folder }”

pages-home-played = 玩过：{ $when }

pages-home-world-open = 编辑 / 检查
pages-home-world-ok = 模组都在
    .tip = 在这个世界里玩过的所有模组，都已装好并且是开着的。
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = 需要模组
    .tip = 不要在没有模组时进入这个世界：属于模组的东西都会消失。请先在上方选择带模组的游戏版本。

pages-home-world-lacking = 缺少 { $n } 个模组
    .tip = 先别进这个世界：属于这些模组的东西都会消失。需要的模组：{ $names }。能修好它的按钮在上面的“要做的事”里。

pages-home-last = { $what }（{ $when }）

pages-home-undo = 恢复
    .tip = 恢复成原来的样子。恢复前我会先告诉你具体会恢复什么。

pages-home-history = 全部记录

pages-build-about = 游戏 { $game } 里装着的所有东西

pages-build-add = 添加新内容
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = 从文件添加模组……
    .tip = 我会从 .jar 文件安装你自己的模组，比如从作者网站下载的文件。我会先检查，然后才问你。也可以把文件拖进窗口。
pages-build-file-pack = 从文件添加资源包……
    .tip = 我会从 .zip 文件安装资源包，比如从作者网站下载的文件。你的文件会留在原处。也可以把文件拖进窗口。
pages-build-file-shader = 从文件添加光影……
    .tip = 我会从 .zip 文件安装光影，比如从作者网站下载的文件。你的文件会留在原处。也可以把文件拖进窗口。

pages-show-updates-n = 有更新的 · { $n }

pages-update-all = 全部更新（{ $n }）
    .tip = 更新此选项卡中已启用的文件。先显示更新内容。

pages-libraries-fold = 前置库 · { $n }
    .show = 显示
    .hide = 收起

pages-notes = 只是告诉你一声：可以不管

pages-notes-hint = 勾选想移除的：可以一次选好几个

pages-notes-unused = 多余的前置库
    .count = { $n } 个多余的前置库
    .why = 它们是给其他模组用的，但现在没有模组在用。可以移除。

pages-notes-unknown = 不是来自 Modrinth 的模组
    .count = { $n } 个不是来自 Modrinth 的模组
    .why = 是你自己从 CurseForge、GitHub 或作者的网站下载的吗？那就没问题。不记得了——最好移除。

pages-notes-old = 很久没有更新
    .count = { $n } 个很久没有更新
    .why = 只要它们还能用，就没关系。要是不能用了，“{ care-similar }”按钮可以帮你找到替代的。

pages-notes-rest = 其他
    .count = { $alone ->
        [yes] { $n } 条提示
       *[no] 还有 { $n } 条
    }

pages-notes-years = { $years } 年多以前

pages-notes-archived = 作者已经不再开发它

pages-notes-folder = “{ $mods }”文件夹里的“{ $folder }”文件夹
    .why = 里面有 { $n } 个模组：游戏不会从里面的文件夹加载模组

pages-notes-loader = { $loader } { $version } 出了
    .why = 你现在是 { $have }。{ $how ->
        [launcher] 它由 { $launcher } 安装：可以在实例设置里更新。
        [own] 这个游戏版本看起来是手动设置过的，所以 Modivi 不会改动它：安装程序会在旁边装一个新版本，里面没有这里加进去的内容。
       *[here] {""}
    }不一定要更新，但有些新模组需要它

pages-notes-format = { $kind ->
        [data] 世界“{ $world }”的数据包，为另一个游戏版本而做：可能不能用。现在已关闭
       *[pack] 为另一个游戏版本而做：有些图片可能显示不对。现在已关闭
    }

pages-notes-over = 替换了“{ $other }”里的 { $n } 张图片。这很正常——资源包本来就是这样工作的

pages-notes-server = 只给服务器用：在普通游戏里它什么也不做
pages-notes-clash = 和“{ $other }”一起用可能出问题——其中一个的作者是这么写的
pages-notes-stray = 在“{ $folder }”文件夹里。游戏用不到它，它也不碍事
pages-notes-gone = 在游戏里已启用，但文件不存在。游戏启动时会自己把它从列表里去掉

pages-notes-similar-tip = 打开模组页面里类似模组的那一部分

pages-remove-tip = 文件不会被删除——可以在“{ history-title }”里恢复

pages-issue-mod-page = 模组网站

pages-issue-mod-page-tip = 会在浏览器里打开模组文件里写的那个网站：
    { $url }

pages-issue-loader-site = { $loader } 官网

pages-issue-loader-site-tip = 会在浏览器里打开 { $loader } 官网。请在那里下载安装程序，运行它，然后选择{ $place ->
        [server] { common-install-server }，再选这个服务器的文件夹。安装程序会提醒文件夹不是空的，这没关系
       *[game] { common-install-client }
    }。你的模组会留在原来的位置。
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = 会在浏览器里打开 { $loader } 官网。请在那里下载安装程序并运行：新版本会出现在启动器里，和这个版本并列。你的模组会留在原来的位置。
    { $url }

pages-search-hint = { $tab ->
    [packs] 在资源包中搜索（{ $keys }）
    [shaders] 在光影中搜索（{ $keys }）
    [datapacks] 在数据包中搜索（{ $keys }）
   *[mods] 在模组中搜索（{ $keys }）
}
pages-found = 显示 { $shown } / { $all }
pages-found-layout = 显示 { $shown } / { $all }。好像开着别的键盘布局，正在搜索“{ $query }”。

pages-show-all = 全部

pages-show-updates = 有更新的

pages-show-off = 已关闭的

pages-show-unknown = 不是来自 Modrinth

pages-mismatch = 有一个模组需要其他 Minecraft 版本。
pages-clash = 有两个模组不能一起用。
pages-separate = 常规更新。{ $name } 的问题仍会存在。
pages-problems = 有问题
pages-no-problems = 未发现问题
pages-sort-problems = 问题优先
pages-review = 查看原因
pages-later = 稍后处理
pages-sort-name = 按名称

pages-sort-newest = 新的在前

pages-sort-biggest = 大的在前
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = 显示方式

pages-view-list = 直接列表

pages-view-series = 系列和附属

pages-view-authors = 按作者

pages-view-categories = 按分类

pages-bulk-hint = ——打勾，就能一次启用、关闭或更新好几个

pages-bulk-update = 更新（{ $n }）

pages-empty-none = { $tab ->
    [packs] 还没有资源包
    [shaders] 还没有光影
    [datapacks] 还没有数据包
   *[mods] 还没有模组
}
pages-empty-find = { $tab ->
    [packs] 找资源包
    [shaders] 找光影
    [datapacks] 找数据包
   *[mods] 找模组
}
pages-empty-found = { $tab ->
    [packs] 资源包里没有“{ $query }”
    [shaders] 光影里没有“{ $query }”
    [datapacks] 数据包里没有“{ $query }”
   *[mods] 模组里没有“{ $query }”
}
    .text = 检查一下拼写，或者在 Modrinth 上找找新的。
pages-empty-found-in = { $tab ->
    [packs] “{ $filter }”的资源包里没有“{ $query }”
    [shaders] “{ $filter }”的光影里没有“{ $query }”
    [datapacks] “{ $filter }”的数据包里没有“{ $query }”
   *[mods] “{ $filter }”的模组里没有“{ $query }”
}
pages-empty-show = { $show ->
    [updates] 没有更新：这里都是最新的
    [off] 没有已关闭的：这里都已启用
   *[unknown] 这里的都在 Modrinth 上
}
pages-empty-show-all = 显示全部
pages-empty-all = { $tab ->
    [packs] 在全部资源包中搜索（{ $n }）
    [shaders] 在全部光影中搜索（{ $n }）
    [datapacks] 在全部数据包中搜索（{ $n }）
   *[mods] 在全部模组中搜索（{ $n }）
}
pages-empty-clear = 清空搜索
pages-empty-catalog = 在 Modrinth 上搜索“{ $query }”

pages-group-world = 世界“{ $name }”

pages-group-series = “{ $name }”系列

pages-group-addons = “{ $name }”和它的附属

pages-group-other-authors = 其他作者

pages-group-no-category = 没有分类

pages-group-alone = 独立的

pages-row-spare = 多余的副本：旁边还有 { $version }——游戏只会用一个
pages-row-not-mod = 看起来不是模组——游戏不会加载它
pages-row-not-mod-why = 看起来不是模组——游戏不会加载它（{ $why }）

pages-row-unused = 现在没有模组需要它

pages-row-needed = 这些需要它：{ $names }

pages-row-remove-tip = 我会放进备份——可以在“{ history-title }”里恢复
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }，{ $version }，{ pages-pill-off }
           *[yes] { $name }，{ $version }
        }
        [no] { $on ->
            [no] { $name }，{ pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }：{ $name }

pages-crashes-none = 没有崩溃过

pages-crashes-none-text = 如果游戏崩溃了，这里会显示什么坏了，哪些模组有关，可以试试什么。

pages-crashes-calm = 现在一切平静

pages-crashes-calm-text = 最近的崩溃没有再出现。下面是当时发生的事，以防万一。

pages-crashes-fresh = 游戏最近崩溃过：{ $n } 种原因

pages-crashes-fresh-text = 相同的崩溃放在一起。每个都有：什么坏了，哪些模组有关，可以试试什么。

pages-crashes-old = 旧的崩溃——没有再出现（{ $n }）
pages-crashes-new = 游戏崩溃了。什么坏了、可以试试什么，在“{ main-nav-crashes }”里。
pages-crashes-new-startup = 游戏没能启动。原因和怎么办，在“{ main-nav-crashes }”里。

pages-crash-report = 游戏崩溃了{ $n ->
        [1] {""}
       *[other] {" "}{ $n } 次
    }

pages-crash-startup = 游戏没能启动{ $n ->
        [1] {""}
       *[other] {" "}{ $n } 次
    }

pages-crash-driver = 显卡驱动出错了{ $n ->
        [1] {""}
       *[other] {" "}{ $n } 次
    }

pages-crash-memory-out = 电脑内存不够了{ $n ->
        [1] {""}
       *[other] {" "}{ $n } 次
    }

pages-crash-open-log = 打开日志

pages-crash-open-report = 打开报告

pages-crash-open-tip = 会用记事本打开

pages-crash-open-gz-tip = 会在文件夹里显示这个文件：它是压缩过的

pages-crash-where = 出问题的地方：{ $kind ->
        [block] 方块
        [mob] 生物
        [item] 物品
       *[picture] 图片
    }“{ $name }”

pages-crash-suspects = 有关的模组

pages-crash-pack = 资源包：它改动了游戏出问题时正在处理的东西，当时是启用的

pages-crash-pack-off-tip = 我会在游戏设置里关掉这个资源包。想再启用，点一下按钮。

pages-crash-calm = 之后你又玩了 { $n } 次，没有再崩溃。

pages-crash-after = 崩溃是从{ $ago }的改动之后开始的：{ $steps }{ $rest ->
        [0] {""}
       *[other] {" "}以及另外 { $rest } 项
    }。如果在这些改动之前一切正常，就恢复原样。

pages-crash-undo = 恢复原样

pages-crash-changed-since = 这次崩溃之后你又改过模组（{ $ago }）。请进游戏看看它还会不会出现。

pages-crash-later = 这次崩溃之后游戏能启动，但还没有一局是进入世界后平安退出的。等有了，这个崩溃就会放进旧的里面。

pages-crash-came-back = 这个崩溃以前消失过，后来又回来了。

pages-crash-details = 详细信息
pages-crash-hide = 从主页隐藏
pages-crash-show = 在主页重新显示
pages-crash-started = 之后游戏已成功启动。

pages-crash-shaders = 崩溃时的光影：{ $list }

pages-crash-shaders-off = 没开

pages-crash-memory = 游戏最多有 { $memory } 内存

pages-crash-mib = MB

pages-crash-times = 时间：{ $list }

pages-changed-none = 自上次没崩溃的游戏（{ $calm }）以来，模组和资源包都没有变化。

pages-changed-head = 自上次没崩溃的游戏（{ $calm }）以来有什么变化

pages-changed-pack-on = 已启用资源包“{ $name }”

pages-changed-pack-off = 已关闭资源包“{ $name }”

pages-changed-added-mod = 已添加模组“{ $name }”{ $version }

pages-changed-added-library = 已添加前置库“{ $name }”{ $version }

pages-changed-removed-mod = 已移除模组“{ $name }”

pages-changed-removed-library = 已移除前置库“{ $name }”

pages-changed-version = “{ $name }”：以前是 { $then }，现在是 { $now }

pages-changed-suspect = 它也和这次崩溃有关

pages-changed-versions-tip = 可以换回以前的版本 { $version }

pages-changed-more = 还有 { $n } 项改动

pages-tip-memory = 设置为 { $gb } GB

pages-tip-memory-tip = 我会改你在启动器里那个配置的内存。可以在“{ history-title }”里恢复。

pages-tip-copy-path = 复制路径

pages-tip-copied = 已复制

pages-tip-graphics = 图形设置

pages-tip-graphics-tip = 会打开 Windows 的图形设置

pages-tip-versions-tip = 装这个模组的另一个版本

pages-tip-cleanup-tip = 看看什么占了多少空间，并删除旧文件

pages-why-named = 模组加载器点了它的名

pages-why-owner = { $kind ->
        [block] 这是它的方块
        [mob] 这是它的生物
        [item] 这是它的物品
        [picture] 这是它的图片
       *[other] 这是它的东西
    }

pages-why-code = 出错的时候，它的代码正在运行

pages-why-mixin = 它的代码插进了游戏出问题的那个地方

pages-why-engine = 几乎所有错误都会经过它——它自己很少出错

pages-why-gone = 现在没有安装

pages-why-updated = 后来更新过：以前是 { $then }，现在是 { $now }

pages-authors-looking = 正在查模组作者是不是已经知道这个错误……

pages-authors-search = 去模组作者那里查一查

pages-authors-search-tip = 我会在模组的 GitHub 页面上找类似的错误报告

pages-authors-error = 没能去作者那里查：{ $error }

pages-authors-none = 模组作者那里没有找到类似的报告。

pages-authors-open = 打开模组的问题页面

pages-authors-open-tip = 在那里可以把这次崩溃告诉作者

pages-authors-known = 模组作者知道这个错误

pages-authors-alike = 模组作者那里有类似的——也许就是它

pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] 还没修好
        [fixed] 已标记为修好：新版本的模组会有帮助
       *[closed] 已关闭，没有修复
    } · 更新于 { $when }

pages-settings-mod-tip = 这个模组的设置——和模组自己的一样

pages-settings-shader-tip = 这个光影的设置——和 Iris 里的一样

pages-one-shader = 请选择一个光影包。一次只能启用一个。

pages-fix-wait = 修复已在队列中，或模组版本已固定。
