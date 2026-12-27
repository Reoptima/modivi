# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = 辅助功能
access-about = Modivi 怎样显示文字、颜色和动画。“{ common-as-system }”就是按电脑上的设置来。

## The choices of a part ({ common-as-system } comes first)
access-on = 开
access-off = 关
# «Меньше движения»: always less motion, or never.
access-always = 总是
access-never = 从不

## The parts of the section
access-contrast = 高对比度模式
    .text = 颜色更清楚：文字、边框和图标更容易看清。
# Under a part's choices, when the system has it on now.
access-contrast-system = 系统现在开着高对比度。
access-text = 文字大小
    .text = 窗口里的一切都会变大：文字、按钮、图标。
    .keys = 也可以用按键：{ $key } 加上加号或减号；{ $key } 加 0 恢复成系统的大小。
# $n: the system's text size in per cent.
access-text-system = 系统的文字比平常大：{ $n }%。
access-calm = 减少动画
    .text = 窗口和列表会直接出现，没有平滑的移动。
access-calm-system = 系统现在关着动画效果。
access-calm-playful = 也会关掉“{ setup-title }”里的俏皮动画。
access-messages = 消息
    .text = 窗口下方会出现消息，说明做了什么，并带有“{ windows-undo }”按钮。
access-stay = 消息不会自己消失
    .tip = 消息会一直留着，直到你按“{ windows-toast-hide }”。
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = 和系统通知显示一样久：{ $n } 秒
access-reader = 屏幕阅读器
access-reader-windows = Modivi 可以和屏幕阅读器一起用：NVDA、JAWS、讲述人。
access-reader-mac = Modivi 可以和屏幕阅读器 VoiceOver 一起用。
access-reader-linux = Modivi 可以和屏幕阅读器 Orca 一起用。
access-reader-on = 现在有屏幕阅读器在运行。

## The welcome, shown once when the system has something of it on
access-welcome-lead = 系统里已开启：
# The tick under each thing the system has on.
access-welcome-use = 在 Modivi 里也使用
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = 在 Modivi 里也使用：{ $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }：{ $n }%
# $n: seconds.
access-welcome-notices = 通知显示更久：{ $n } 秒
    .text = Modivi 的消息也会显示更久。
access-welcome-reader = 有屏幕阅读器在运行
access-welcome-later = 以后也能改：“{ main-nav-more }”→“{ access-title }”
access-welcome-go = 继续
