main-logo-tip = Modivi 来自拉丁语 modus vivendi，意思是“相处的方式”：让模组们和睦相处

main-help-tip = 怎么使用这个程序：简短的新手导览

main-lang-tip = 窗口语言

main-tagline = 让 Minecraft 模组和世界井井有条

main-game = 游戏
    .none = 没找到
    .tip = Modivi 检查其模组的配置。通常是你最后玩的那个。
    .tip-others = 检查哪个配置：Minecraft 启动器里的，还是其他启动器里的。

main-game-instance = { $name }（{ $launcher }）

main-play = 开始游戏
    .open = 游戏已打开

main-play-running = 游戏已经打开了

main-play-lost = 我会打开 { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 启动器
    }。不过先别进入{ $place }：你在那里玩的时候装着“{ $name }”，现在它不在了，属于它的东西都会消失。怎么修好，去“我的游戏”页面看看吧。

main-play-errors = 我会打开 { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 启动器
    }。不过先去“我的游戏”页面修好 { $n } 个错误，否则游戏可能打不开。

main-play-ready = { $launcher ->
        [prism] 我会打开 Prism Launcher——在里面启动实例“{ $game }”
        [modrinth] 我会打开 Modrinth App——在里面启动实例“{ $game }”
        [curseforge] 我会打开 CurseForge App——在里面启动实例“{ $game }”
        [atlauncher] 我会打开 ATLauncher——在里面启动实例“{ $game }”
       *[official] 我会打开 Minecraft 启动器——在里面点“开始游戏”
    }

main-launcher-opening = 正在打开 { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 启动器
    }……

main-launcher-failed = 没能打开 { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 启动器
    }
main-play-none = 这台电脑上找不到{ $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] Minecraft 启动器
    }。请自己打开。

main-refresh = 重新检查
    .tip = 重新查看文件和更新

main-checked = { $n ->
        [0] 暂时没有需要检查的内容
       *[other] 已检查 { $n } 个文件，用时 { $whole }.{ $tenths } 秒
    }

main-offline = 连不上 Modrinth——没有检查更新
main-offline-down = Modrinth 现在出故障了——没有检查更新
main-offline-closed = Modrinth 不让这个网络连接——没有检查更新
main-offline-busy = Modrinth 让你等一分钟——没有检查更新
main-offline-old = Modrinth 不再回应这个版本的 Modivi——请更新 Modivi
main-offline-clock = 电脑的时钟好像不对——没有检查更新
main-offline-swapped = 有东西在拦截与 Modrinth 的连接（杀毒软件、学校或公司的网络）——没有检查更新
main-offline-remembered = 模组显示的是上次问 Modrinth 时（{ $ago }）的信息。

main-nav-home = 我的游戏

main-nav-build = 我的模组

main-nav-more = 更多

main-nav-crashes = 崩溃

main-nav-catalog = 发现新内容

main-running = 游戏现在是打开的
    .text = 可以安装和更新：关掉游戏后就会装上。

main-loading = 正在看看你装了什么……

main-loader = 把 { $loader } 更新到 { $version }？
    .ok = 更新
    .note = 我会做和 { $name } 安装程序一样的事：添加新版本，并让启动器里你的配置改用它。模组都会留在原处。
    .note-own = 我只会替换这个版本文件里属于 { $name } 的部分，其余保持不变。所有启动这个版本的配置都会用上新的加载器。你的模组会留在原来的位置。

main-memory = 给游戏设置 { $gb } GB 内存？
    .ok = 设置
    .note = 我只会修改你在 Minecraft 启动器里那个配置的内存（在“[JVM 参数](term-jvm-args)”里，-Xmx 后面的数字）。其他都保持原样。

main-close-launcher = 请先关掉 Minecraft 启动器，否则它可能会覆盖自己的设置。所有改动都可以在“{ history-title }”里恢复。

main-update-files = { $kind ->
        [mods] 更新 { $n } 个模组？
        [packs] 更新 { $n } 个资源包？
        [shaders] 更新 { $n } 个光影？
        [datapacks] 更新 { $n } 个数据包？
       *[files] 更新 { $n } 个文件？
    }
    .ok = 更新
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = 替换前，Modivi 会检查下载的文件和已启用的模组。如果出现新冲突或无法完成检查，模组将保持不变。
main-back-files = { $n ->
        [1] 换回旧版吗？
       *[other] 把 { $n } 个文件换回旧版吗？
    }
    .ok = 换回

main-remove-files = 移除 { $n } 个文件？
    .ok = 移除

main-remove-some = 移除选中的（{ $n }）？

main-off-files = 关闭 { $n } 个文件？
    .ok = 还是要关闭

main-needed-by = 这些模组需要“{ $name }”：{ $users }。没有它，它们就不能用了。

main-worlds-risk = 你在{ $place }里玩的时候装着“{ $name }”。如果没有它就进入那里，里面属于它的东西（建筑、物品、生物）会永久消失。只要你不进去，就什么都不会丢：模组还能恢复。

main-update-line = { $name }：从 { $from } 升到 { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = 进行 { $n } 项更改？
    .ok = 进行更改
main-group-off = Modivi 自己修不了的——可以关掉
main-changes-left = 还有 { $n } 个问题没有按钮：怎么办写在“{ main-nav-home }”里的问题中。
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = 移除“{ $name }”（{ $file }）
main-change-off = 关闭“{ $name }”
main-change-on = 启用“{ $name }”
# $to: the new version (may end with a mark like " (测试版)").
main-change-update = 把“{ $name }”更新到 { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = 更改设置文件 { $file }
main-change-other = 其他修复

main-switch-stopped = 没动模组：启动器还停留在原来的游戏版本

main-failed-error = 没能完成：{ $error }

main-check-head = { $folder } · { $game } · { $ms } 毫秒

main-check-counts = 模组 { $mods }，前置库 { $libraries }，资源包 { $packs }，光影 { $shaders }，数据包 { $datapacks }，Modrinth 上有 { $known }

main-check-offline = Modrinth 不可用：{ $error }

main-check-error = 错误

main-check-warning = 注意

main-check-info = 信息

main-check-update = 更新

main-check-crash = 崩溃

main-check-page = 模组页面：{ $url }
main-check-site = { $loader } 官网：{ $url }

main-check-not-in-all = 不在“全部更新”里

main-check-came-back = 以前消失过，后来又出现了

main-check-quiet = 没再出现过：之后平安玩了 { $n } 次

main-check-suspects = 嫌疑：{ $names }

main-check-changed = 自上次游戏（{ $game }）以来有变化：{ $list }

main-check-unchanged = 自上次游戏（{ $game }）以来有变化：没有

main-check-button = 按钮

main-task-install = 安装 { $name }
main-task-installs = 安装 { $n } 个模组
main-task-updates = 更新 { $n } 个模组
main-task-undo = 恢复原样
main-task-changes = { $n } 项更改
main-why-version = 这是给游戏 { $was } 准备的，但现在装的是 { $now }。去模组列表看看：那里会有新版本的更新。

main-play-after = 先把队列里的装好，然后我会自己打开启动器。
main-play-after-set = 全部装好后游戏会自己打开。再点一次就不打开了。
main-game-named = 配置：{ $game }
main-why-needed = 现在需要“{ $name }”的有：{ $users }。如果还是要移除它，请在模组列表里再点一次“{ pages-remove }”。

main-task-new-install = 创建配置“{ $name }”

main-why-copies-before = 在这之前世界没有复制成功，所以后面什么都没有改。
main-why-undo-before = 前一条改动没能完整恢复，为了不让文件混在一起，剩下的我没有动。没有恢复的：{ $n } 次改动。可以在“{ history-title }”里重新恢复。

main-task-key = 更改按键设置

main-task-distance = 更改渲染和模拟距离

main-task-move = 换到 Minecraft { $mc }
main-task-copy-world = 世界“{ $name }”的副本
main-task-world-back = 用副本恢复世界“{ $name }”
main-worlds-stopped = 没有用副本恢复世界：要先恢复其他所有内容
