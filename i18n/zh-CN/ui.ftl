ui-tag-beta = {" "}（测试版）

ui-tag-alpha = {" "}（早期版）

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names }，还有 { $rest } 个
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }，{ $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }，{ $n }，更新：{ $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = { $n } 秒后可以按
ui-wait-ok = { $ok }（{ $n }）
ui-wait-early = 再等 { $n } 秒：按钮上的线填满后就能按了。
ui-waiting = 请稍等
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = 也可以按 Alt + 左方向键，或鼠标侧面的“后退”键。

ui-failed-start = 没能

ui-category-adventure = 冒险

ui-category-cursed = 奇特

ui-category-decoration = 装饰

ui-category-economy = 经济

ui-category-equipment = 装备

ui-category-food = 食物

ui-category-game-mechanics = 游戏机制

ui-category-library = 前置库

ui-category-magic = 魔法

ui-category-management = 管理

ui-category-minigame = 小游戏

ui-category-mobs = 生物

ui-category-optimization = 优化

ui-category-social = 社交

ui-category-storage = 存储

ui-category-technology = 科技

ui-category-transportation = 交通

ui-category-utility = 实用工具

ui-category-worldgen = 世界生成

ui-sides-both-optional = 在游戏里需要；服务器可装可不装

ui-sides-both = 游戏和服务器都需要

ui-sides-client = 只在游戏里需要：[仅客户端模组](term-client-mod)

ui-sides-server = 只在服务器上需要：[仅服务端模组](term-server-mod)

ui-sides-client-plain = 只在游戏里需要

ui-sides-server-plain = 只在服务器上需要

ui-count-millions = { $whole }.{ $tenth }M

ui-count-thousands = { $n }K
ui-thousands = {","}

ui-size-gb = { $whole }.{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $month }月{ $day }日

ui-ago-now = 刚刚

ui-ago-minutes = { $n } 分钟前

ui-ago-hours = { $n } 小时前

ui-ago-days = { $n } 天前

ui-files = { $n } 个文件

ui-size-mb-tenths = { $whole }.{ $tenth } MB
ui-retry = 重试
ui-details = 详情
ui-copy = 复制

ui-wait-skip = 不再等待
    .tip = 按钮会立刻可以按，问题仍会出现。想重新等待，可以在“{ setup-title }”里打开。
