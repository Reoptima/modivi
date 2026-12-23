

windows-undo = 恢复

windows-tick-all = 全选

windows-untick-all = 全不选

windows-toast-done = 完成

windows-toast-done-n = 完成：{ $n } 项改动

windows-toast-failed = { $line }（一共 { $n } 项改动）

windows-toast-cancel = 撤销

windows-toast-undo-tip = 恢复原样：文件在备份里等着

windows-toast-hide = 隐藏

windows-undo-title = 恢复原样？

windows-undo-toast-note = 这次改动之后出现的东西不会被删除——它们会放进备份。

windows-news = 新内容：
windows-news-of = 新内容：{ $name }
windows-news-fold = 新内容

windows-careful = 小心

windows-peek-waiting = 正在检查更新后会不会出问题……

windows-peek-failed = 没能检查会不会出问题：{ $error }

windows-peek-fine = 检查过了：根据模组自己写的内容，更新后不会出问题。

windows-peek-breaks = 新版本自己写明了：和你现在装的东西搭配，游戏会打不开。

windows-peek-after = 更新后：{ $problem }

windows-peek-update-too = 顺便更新“{ $name }”

windows-peek-hold = 先不更新“{ $name }”
    .tip = 我会取消勾选。等其他模组出了合适的版本，你再更新

windows-peek-unread = 有些新版本没能读取：{ $errors }

windows-kept = 保持不变（{ $n }）

windows-close-launcher = 请先关掉游戏和 Minecraft 启动器。

windows-close-game = 游戏现在是打开的：关掉后就会装上。如果出了问题——所有改动都可以在“{ history-title }”里恢复。
windows-back-anytime = 如果出了问题——所有改动都可以在“{ history-title }”里恢复。
windows-close-server = 请先停止服务器。如果出了问题——所有改动都可以在这个服务器的“{ history-title }”里恢复。

windows-ok-count = { $ok }（{ $n }）

windows-strange = 要安装不是来自 Modrinth 的模组吗？
    .ok = 安装
    .wait = 请等几秒钟，读一读这里写的话
    .text = 模组是一种程序：在游戏里，它能在电脑上做任何程序都能做的事。下面的文件不是来自 Modrinth，Modivi 没法核对它们：
    .trust = 只有信任发送的人，才安装它们。
    .antivirus = 安装之前，杀毒软件会检查每个文件。
    .antivirus-off = 杀毒软件已关闭或者没有，所以没法检查这些文件。
    .antivirus-none = 在这台电脑上，Modivi 没法用杀毒软件检查文件。

windows-danger = 杀毒软件发现了危险的模组
    .text = 杀毒软件检查了不是来自 Modrinth 的模组，发现里面有危险内容。Modivi 没有安装：
    .advice = 最好不要再拿发送这些文件的人给的文件，也不要自己打开这些文件。
    .ok = 知道了

windows-viewer-count = { $n } / { $all }

windows-viewer-next = 下一张
windows-toast-in = { $what }（在“{ $game }”）

windows-way-own = 作为单独的配置
    .tip = 独立文件夹：模组、设置和世界都是自己的。你的游戏不变。
windows-way-add = 加到我的模组
    .tip = 整合包的模组会加到“{ $game }”里你的模组旁边。你的模组保留。
windows-way-advice = 推荐
windows-way-name = 名称
windows-way-folder = 文件夹
windows-way-other-folder = 其他文件夹…
windows-way-mine = 带上我的游戏设置：按键、语言、声音和服务器列表
windows-way-will = 将会这样
windows-way-will-install = Minecraft 启动器里会出现带独立游戏文件夹的配置“{ $name }”。
windows-way-will-plain = 游戏本身由启动器在第一次启动时下载。
windows-way-will-loader = Modivi 会在那里装上用于 Minecraft { $mc } 的 { $loader } { $version }。游戏本身由启动器在第一次启动时下载。
windows-way-will-files = 整合包的 { $n } 个文件会放进文件夹。
windows-way-will-remove = 可以在“{ games-title }”里整个移走这个配置：什么都不会删除，文件夹会进备份。
windows-way-line = •  { $line }
windows-way-what = 要拿的：{ $n } / { $total }
windows-way-launcher = 如果 Minecraft 启动器开着，请关掉它：它会改写自己的配置列表。
windows-way-ok = 创建配置
windows-toast-show = 显示
windows-way-where = 在哪里玩
windows-way-official = { games-official }
windows-way-will-modrinth = Modrinth App 还没装过这个游戏，所以由 Modrinth App 自己打开整合包：它会装好游戏并马上创建配置。
windows-way-will-theirs = 模组和游戏本身由 { $launcher } 下载。回到 Modivi 后，新实例会出现在“{ games-title }”里；要移走它，请在 { $launcher } 里操作。
windows-way-open = 在 { $launcher } 中打开
windows-way-opened = { $launcher } 正在打开整合包
windows-way-not-opened = 无法打开 { $launcher }
windows-way-will-install-in = { $launcher } 里会出现配置“{ $name }”。
windows-way-will-their-loader = { $launcher } 会在第一次启动时下载用于 Minecraft { $mc } 的 { $loader } { $version } 和游戏本身。
windows-way-will-their-plain = { $launcher } 会在第一次启动时下载游戏本身。
windows-way-will-remove-in = 可以在 { $launcher } 里移走这个配置。
windows-way-close = 如果 { $launcher } 开着，请关掉它：Modivi 会把新配置写进它的列表。
windows-way-will-their-ready = { $launcher } 里已经有带 { $loader } { $version } 的 Minecraft { $mc }：配置马上就能玩。

windows-way-archive = 启动器会打开整个压缩包，包括来自 Modrinth 以外的模组。Modivi 不会对它们进行病毒扫描。请只打开可信的整合包。

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [{ $ago }发布](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [{ $ago }发布](term-fresh)，但“{ $name }”需要它
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] 这些更新发布都不到一天，所以都没有勾选。可以等到明天，或者勾选你需要的。
       *[no] 有 { $n } 个更新发布还不到一天，所以没有勾选。现在就需要的话，请自己勾选。
    }
