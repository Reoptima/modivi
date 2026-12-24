setup-lang-title = 语言
setup-lang-game = 和游戏一样：{ $name }
setup-lang-system = 和电脑一样：{ $name }
setup-lang-default = 默认：{ $name }
setup-lang-hint = 这是程序窗口里的文字。模组的名称和介绍仍然是作者写的样子。
setup-look-title = 外观
setup-theme-system = { common-as-system }
setup-theme-light = 浅色
setup-theme-dark = 深色
setup-playful = 俏皮动画
    .text = 开关会弹一下，标签的高亮会跟着点击伸展，勾选会自己画出来，数字会跳一下，等待时会出现像创建世界时那样的小方块，全部修好时会冒出火花。窗口和列表无论如何都会平滑出现，这样能看出哪里变了。
setup-playful-calm = 现在看不到：“{ access-title }”里开着“{ access-calm }”。
setup-playful-system = 现在看不到：系统关着动画效果。
setup-festive = 节日外观
    .text = 12月15日至1月14日，菜单里的 Modivi 字样上会有积雪。高对比度模式下没有。
setup-look-hint = “和电脑一样”就是按电脑设置里选的，用浅色或深色。
# The line under the look in the settings: it opens «Специальные возможности».
setup-access = 高对比度模式、大号文字和减少动画都在“{ access-title }”里。
    .open = 打开
setup-card-title = 显卡
setup-card-hint = 由哪块显卡来绘制 Modivi 的窗口。用高性能显卡时，世界的 3D 地图更流畅，但 Modivi 占用的内存更多，电脑声音更大，电池也耗得更快。游戏本身不受影响。
setup-card-system = 由 Windows 决定
setup-card-light = 省电：{ $name }
setup-card-fast = 高性能：{ $name }
setup-card-now = 现在由 { $name } 绘制。
setup-card-later = 重新打开 Modivi 后生效。
setup-card-reopen = 重新打开
    .busy = { update-restart.busy }
setup-card-windows = 可以在 Windows 的图形设置里为 Modivi 选择显卡。
    .open = { pages-tip-graphics }
setup-title = 设置
setup-about = 语言、游戏内存，以及提醒哪些更新。
setup-channel-title = 提示哪些更新
setup-channel-release = 只要稳定版（最好的选择）
    .tip = 作者认为已经做好的版本
setup-channel-beta = 稳定版和测试版
    .tip = 测试版差不多做好了，但可能有错误
setup-channel-alpha = 全部，包括早期版
    .tip = 最新，也最不成熟
setup-channel-hint = 这不会改变已经装好的版本——只影响会提示你更新的内容。
setup-precheck-title = 更新和安装之前
setup-precheck = 检查会不会出问题
setup-precheck-hint = 我会从新版本和你要安装的模组里读出它们需要哪些模组和哪些版本，有东西会不能用时提前告诉你。为此我只下载每个文件的一部分：一般 100 KB 到 1 MB，最大的模组要几 MB。如果你的网络有流量限制，可以取消勾选。
setup-precheck-big = 大型整合包也提前检查
    .hint = 我会提前弄清有多少模组可以更新。一般最多读取 15 MB，而且只在出了新版本时才读。一次不会超过 50 MB：在大型整合包里，按下“{ pages-ups-new.button }”之后才会显示数量。勾选后会马上全部读取。
setup-parts-title = 下载
setup-parts = 分成小块下载
setup-parts-hint = 如果下载卡住或非常慢，Modivi 会自动把文件分成小块，几块同时下载，并照常校验。网络恢复正常后，一切照常进行。
setup-parts-on = 现在已开启。
setup-parts-off = 现在不需要。
setup-memory-title = 游戏内存
setup-memory-none = 启动器里没有这个游戏版本的安装，所以这里不能改内存。
setup-memory-other = 这个实例的内存要在 { $launcher } 的设置里改。
setup-memory-now = 现在游戏最多可以用 { $now }。
setup-memory-now-pc = 现在游戏最多可以用 { $now }。电脑一共有 { $pc } GB。
setup-memory-too-much = 这超过了电脑内存的一半。如果游戏和其他程序都开始变卡，请调小一点。
setup-memory-gb = { $gb } GB
setup-memory-set = 设置为 { $gb } GB
    .tip = 我只会改你在启动器里那个安装的内存——可以在“{ history-title }”里恢复
setup-memory-is = 已经是 { $gb } GB
setup-memory-hint = 一般 4–6 GB 就够了，大型整合包和光影要 6–8 GB。我不会建议超过[电脑内存](term-ram)的一半：电脑自己也要用内存。
setup-tour-title = 新手教程
setup-tour-again = 再看一遍教程
    .tip = 简短地逛一圈窗口：看看各处是什么

setup-wait-title = 删除前等待

setup-wait-hint = 删除前总会先问一句。为了留时间看清会删掉什么，问题里的按钮要过几秒才能按。取消勾选后，按钮会立刻可以按；问题仍会出现。

setup-wait-copies = “{ history-title }”里的副本
    .text = 永久删除：这些改动就再也无法恢复。

setup-wait-space = { space-title }
    .text = 永久删除“{ space-free-title }”里勾选的内容：模组缓存、旧的游戏日志和崩溃报告、旧副本。

setup-wait-worlds = { space-what-world-backups }
    .text = 会永久删除。删除的副本不能再用来恢复世界。
setup-wait-trim = { world_trim-title }
    .text = 修剪掉的世界部分会放进备份：可以在“{ history-title }”里恢复。

setup-wait-name = { $card }：{ $what }

setup-hint-wait-title = 提示前等待

setup-hint-wait-hint = 游戏本身不给的提示，出现前总会先问一句。为了留时间看清它会显示什么，问题里的按钮要过几秒才能按。取消勾选后，按钮会立刻可以按；问题仍会出现。

setup-hint-wait = 游戏本身不给的提示
    .text = 在整个世界里找一种方块，以及看看没打开过的容器里有什么。
