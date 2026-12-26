no_window-title = Modivi 没有打开
no_window-text =
    Modivi 无法打开窗口。多数情况下是显卡的问题：窗口由 OpenGL 绘制，而 OpenGL 由显卡驱动提供。

    1. 更新显卡驱动（Intel、AMD 或 NVIDIA）。
    2. 如果你是远程连接到这台电脑，或者在虚拟机中打开 Modivi，请直接在电脑上打开它。

    错误内容：{ $error }

no_window-why = Modivi 的窗口由 OpenGL 绘制，如果 OpenGL 无法使用，则由 Direct3D 绘制。两者都由显卡驱动提供。在这台电脑上，两者都没有启动。
no_window-do-update = 请更新显卡驱动，然后重启电脑。新驱动在 { $maker } 的网站上；如果是笔记本电脑，它的厂商网站上也有。
no_window-do-update-any = 请更新显卡驱动，然后重启电脑。新驱动在显卡厂商或电脑厂商的网站上。
no_window-do-install = { $maker } 显卡还没有装自己的驱动：Windows 正在用基本驱动绘制，它的 OpenGL 太旧了。请从 { $maker } 的网站安装驱动，然后重启电脑。
no_window-do-broken = Windows 提示显卡无法工作（代码 { $code }）。原因写在“设备管理器”里显卡的属性中。通常重新安装显卡驱动并重启电脑就能解决。
no_window-do-remote = 你是远程连接到这台电脑的，这样 OpenGL 往往无法使用。请直接在电脑上打开 Modivi。
no_window-do-machine = Modivi 运行在虚拟机（{ $machine }）中，它的显卡不提供所需的 OpenGL。请在虚拟机的设置中开启 3D 加速，或者在普通电脑上打开 Modivi。
no_window-do-again = 现在 OpenGL 有响应了。请再打开一次 Modivi。如果窗口还是没有出现，请更新显卡驱动。
no_window-card = 显卡：{ $name }，驱动 { $version }（{ $year }-{ $month }-{ $day }）
no_window-card-bare = 显卡：{ $name }
no_window-error = Windows 错误：{ $said }（{ $call }，{ $code }）
no_window-error-none = Windows 没有说明原因（{ $call }）
no_window-error-old = 这里的 OpenGL：{ $version }。Modivi 需要 2.0 或更高版本。
no_window-error-other = 错误内容：{ $error }
no_window-site = 打开 { $maker } 的网站
no_window-copy = 复制
no_window-copied = 文本已复制。
