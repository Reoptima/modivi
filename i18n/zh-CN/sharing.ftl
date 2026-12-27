sharing-title = 分享整合包
sharing-about = 把你的整合包用文件、图片或 Wi-Fi 送出去，或者接收别人的。

sharing-give = 分享我的

sharing-take = 获取别人的

sharing-picture = 整合包图片

sharing-picture-hint = 最简单的办法：我来复制一张图片，你把它粘贴到聊天里。收到图片的人只要复制它，在 Modivi 里按“{ sharing-take-paste }”或 { $keys } 就行。图片里只会放 Modrinth 上有的东西。

sharing-picture-make = 生成图片

sharing-wifi = 通过 Wi-Fi，给身边的电脑

sharing-wifi-hint = 两台电脑连着同一个 Wi-Fi 时可以用。所有东西都会传过去，连不是来自 Modrinth 的模组也一样。在那台电脑上打开“{ sharing-take }”和“{ sharing-take-wifi }”。

sharing-wifi-start = 通过 Wi-Fi 分享

sharing-file = 整合包文件

sharing-file-hint = 收到这个文件的人只要在 Modivi 的“{ sharing-take }”里选中它，或者把它拖进窗口，就会有和你一样的模组、资源包和光影。这个文件在 Prism 和 Modrinth App 里也能打开。

sharing-save = 全部保存到“下载”

sharing-pick = 选择放进去什么……
    .tip = 去掉你不想分享的，或者只放需要的

sharing-list = 文字列表

sharing-list-hint = 名称和链接——可以发到聊天里。

sharing-copy = 复制列表

sharing-copied = 列表已复制——粘贴到聊天里就行

sharing-server = 服务器模组

sharing-server-hint = 我会把服务器需要的东西单独放进一个文件夹（不含小地图、光影等“只给眼睛看”的东西），并写明该装哪个 Fabric。

sharing-server-make = 整理服务器模组
sharing-server-own = 服务器就在这台电脑上？请打开“{ own_server-title }”
    .tip = 在那里 Modivi 会自己把服务器的模组和你的对比，并帮你改好

sharing-server-done = 服务器模组已整理好：{ $folder }

sharing-server-failed = 没能整理服务器模组：{ $error }

sharing-take-wifi = 通过 Wi-Fi

sharing-take-wifi-hint = 装着整合包的电脑就在身边、连着同一个 Wi-Fi，并且那边已经点了“通过 Wi-Fi 分享”时可以用。

sharing-take-wifi-find = 找附近的整合包

sharing-take-picture = 用图片

sharing-take-picture-hint = 从聊天里复制整合包图片，然后按“{ sharing-take-paste }”（或 { $keys }）。保存成文件的图片，可以用按钮选择，也可以拖进这个窗口。
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = 粘贴图片
    .tip = 我会像 { $keys } 一样拿到你复制的图片，然后告诉你这个整合包里有什么。
sharing-take-picture-choose = 选择图片……

sharing-take-file = 用文件

sharing-take-file-hint = 用按钮选择整合包文件（.mrpack），或者把它拖进这个窗口。我会先告诉你会有什么变化，然后才会问你。
sharing-take-file-choose = 选择整合包文件……
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = 会打开一个选择文件的窗口，直接在“下载”文件夹里。也可以在任何其他文件夹里选。

sharing-pack-saving = 正在保存整合包……

sharing-pack-saved = 整合包已保存：{ $file }

sharing-pack-failed = 没能保存整合包：{ $error }

sharing-picture-name = Minecraft { $mc } 整合包

sharing-picture-mods = { $n } 个模组

sharing-picture-packs = { $n } 个资源包

sharing-picture-shaders = { $n } 个光影

sharing-picture-how = 复制这张图片，在 Modivi 里按“{ sharing-take-paste }”或 { $keys }，你就会有同样的整合包。

sharing-picture-left = 这些不在 Modrinth 上，放不进图片（{ $n } 个）：{ $names }。这样的文件只能用整合包文件来传。

sharing-picture-copy = 复制图片

sharing-picture-save = 保存到“下载”

sharing-picture-copied = 图片已复制——粘贴到聊天里就行（{ $keys }）

sharing-picture-saved = 图片已保存：{ $file }

sharing-picture-save-failed = 没能保存图片：{ $error }

sharing-picture-too-big = 没能生成图片：这么多文件放不进一张图片。最好保存整合包文件。

sharing-picture-empty = 没能生成图片：选中的文件没有一个在 Modrinth 上。

sharing-give-title = 正在通过 Wi-Fi 分享

sharing-give-code = 整合包代码

sharing-give-how = 在另一台电脑上打开 Modivi，依次点“{ main-nav-more }”“{ sharing-title }”“{ sharing-take }”标签和“{ sharing-take-wifi }”。那里会有代码为 { $code } 的这个整合包。

sharing-give-waiting = 正在等人来接收整合包……

sharing-give-served = 已经给出的文件：{ $n } 个（{ $size }）。

sharing-give-firewall = { $os ->
    [windows] Windows 可能会问能不能让 Modivi 使用网络。请点“{ $allow }”，不然别的电脑看不到你。
    [macos] macOS 可能会问是否允许 Modivi 接受传入连接。请允许，不然别的电脑看不到你。
   *[other] 如果这台电脑开着防火墙，请在防火墙里允许 Modivi 的传入连接，不然别的电脑看不到你。
}
sharing-allow-access = 允许访问
sharing-cancel = 取消

sharing-give-trouble = 别的电脑看不到你？

sharing-give-trouble-text = { $os ->
    [windows] 看看你们是不是连着同一个 Wi-Fi，而且不是访客网络。如果 Windows 问过网络的事，而当时点了“{ $cancel }”，请在 Windows 设置里允许 Modivi 使用网络：在列表里找到 Modivi，两个勾都勾上。这需要这台电脑的管理员权限。
    [macos] 看看你们是不是连着同一个 Wi-Fi，而且不是访客网络。如果 macOS 问过网络的事，而当时拒绝了连接，请在 macOS 的防火墙设置里允许 Modivi 的连接。这需要这台电脑的管理员权限。
   *[other] 看看你们是不是连着同一个 Wi-Fi，而且不是访客网络。如果这台电脑开着防火墙（比如 ufw 或 firewalld），请在里面允许 Modivi 的传入连接。
}

sharing-give-settings = 打开 Windows 设置

sharing-give-stopped = 已停止通过 Wi-Fi 分享：15 分钟里没有人来接收整合包。

sharing-give-failed = 没能开始通过 Wi-Fi 分享：{ $error }

sharing-give-resume-title = 你之前正在通过 Wi-Fi 分享整合包

sharing-give-resume = 你分享整合包的时候 Modivi 关掉了。要再分享一次，让对方能接收完吗？

sharing-give-resume-ok = 再分享一次

sharing-give-resume-no = 不用了

sharing-take-title = 附近的整合包

sharing-take-looking = 正在你的 Wi-Fi 里找整合包……

sharing-take-none = 还没有找到。请检查：

sharing-take-none-shared = 另一台电脑上已经点了“通过 Wi-Fi 分享”，并且能看到代码；

sharing-take-none-network = 你们连着同一个 Wi-Fi，而且不是访客网络；

sharing-take-none-allowed = 如果那边问过能不能让 Modivi 使用网络，需要选择允许。

sharing-take-found = 把代码和那台电脑屏幕上的对一下，然后点“{ sharing-take-get }”。

sharing-take-other-game = 这个整合包是给 Minecraft { $theirs } 的，你的是 { $mine }。

sharing-take-get = 接收

sharing-take-failed = 没能接收整合包：{ $why }

sharing-take-unreachable = 那台电脑没有回应。也许那边的分享窗口已经关了？再试一次。

sharing-take-cut = 连接断了。再试一次。

sharing-take-too-big = 整合包太大了。

sharing-take-listing = 正在接收列表……

sharing-take-unfinished = 还没完成：通过 Wi-Fi 接收的整合包，已收到 { $done } / { $total } 个文件。

sharing-take-wrong = 文件“{ $file }”和列表里写的不一样。

sharing-get-from-friend = 文件会直接从另一台电脑传过来，不需要联网。

sharing-get-title = 正在通过 Wi-Fi 接收整合包

sharing-get-step-list = 列表

sharing-get-step-files = 文件

sharing-get-step-put = 安装

sharing-get-step-check = 检查
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }：已完成
sharing-get-step-now = { $step }：进行中

sharing-get-files = 已收到文件：{ $done } / { $total }（{ $size } / { $all }）

sharing-get-now = 现在：{ $file }

sharing-get-waiting = 现在看不到那台电脑。我会等那边重新打开 Wi-Fi 分享——已经收到的都会留着。

sharing-get-later = 可以关掉这个窗口，甚至关掉 Modivi：下次会从同一个地方继续。

sharing-get-paused = 还没完成：已收到 { $done } / { $total } 个文件。要继续吗？那台电脑需要重新打开 Wi-Fi 分享。

sharing-get-putting = 正在把文件放到位……

sharing-get-done = 好了！所有文件都已到位：{ $n } 个。

sharing-get-missing = 没有到位的文件：{ $n } 个——{ $names }。可以再试一次。

sharing-get-continue = 继续

sharing-get-cancel = 彻底取消

sharing-pick-title = 要放进整合包的东西

sharing-pick-hint = 把不想分享的取消勾选——或者点“{ windows-untick-all }”，再只勾需要的。勾选的模组运行所必需的东西，我会自己放进去。

sharing-pick-find = 搜索……

sharing-pick-mods = 模组（{ $n }）

sharing-pick-libraries = 前置库（{ $n }）

sharing-pick-packs = 资源包（{ $n }）

sharing-pick-shaders = 光影（{ $n }）

sharing-pick-needed = “{ $name }”需要它

sharing-pick-strange = 不是来自 Modrinth：收到时不打勾

sharing-pick-strange-picture = 不是来自 Modrinth：放不进图片

sharing-strangers = 不是来自 Modrinth 的：{ $names }。收到时不会打勾，由收到的人自己决定装不装。

sharing-pick-save = 保存到“下载”（{ $n }）

sharing-pick-picture = 生成图片（{ $n }）

sharing-pick-wifi = 通过 Wi-Fi 分享（{ $n }）


sharing-import-failed = 没能打开整合包：{ $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = 这个文件不是图片，或者无法打开

sharing-import = 安装整合包“{ $name }”？
    .ok = 安装
    .nothing = 没什么可装的：这个整合包里的东西你都已经有了。
    .pick = 选择要装哪些。你自己的、整合包里没有的模组会留在原处。

sharing-world-card-hint = 一个文件：你的世界，加上在里面玩时用的模组。

sharing-world-card-button = 选择世界

sharing-world-take = 带模组的世界

sharing-world-take-hint = 用按钮选择世界文件（.mrpack 或 .zip），或者把它拖进这个窗口。世界会出现在“单人游戏”里你的世界旁边，你自己的世界保持不变。
sharing-world-take-choose = 选择世界文件……

sharing-world-import = 连同模组一起安装世界“{ $world }”吗？
    .alone = 安装世界“{ $world }”吗？

sharing-way-why-game = 这个整合包是为“{ $theirs }”做的，而你的是“{ $mine }”，所以作为单独的配置。你的游戏和世界不变。
sharing-way-why-mods = “{ $game }”里已经有你自己的模组，而整合包是在没有它们的情况下做的，所以作为单独的配置。
sharing-way-name = { $name } { $mc }
sharing-way-pick = 在哪里创建新配置的文件夹

sharing-get-blocked = 杀毒软件已拦截 { $n } 个文件。不会重新下载这些文件。

sharing-changed-pack = 如果整合包有改动，请取消传输并重新选择。
