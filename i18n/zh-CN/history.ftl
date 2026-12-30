history-title = Modivi 改过什么
history-hint = 每个改动都能恢复：旧文件在副本里等着。
history-reading = 正在读取改过的内容……
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = 这里还没有可以撤销的更改。

history-total = 副本占用 { $size }

history-free = 腾出空间……
    .tip = 打开“磁盘空间”：在那里可以一次删掉所有超过一个月的副本
history-folder = 打开副本文件夹


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = 与 { $when } 的记录有相同的文件：它们在磁盘上只占一份空间

history-what-exactly = 具体内容：{ $n } 个文件
history-old = 旧记录：被移除的文件会回来，但新版本会保留——多出来的东西之后“我的游戏”页面会提醒你
history-ai = 由 AI 完成
history-undo = 恢复原样

history-delete-tip = 永久删除这个副本。删掉后，这次改动就再也无法恢复。
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }：{ $what }
history-delete-name = 永久删除副本：{ $what }


history-step-on = 已启用 { $file }
history-step-off = 已关闭 { $file }
history-step-replaced = 已替换 { $file }

history-step-swapped = { $old }，换成了 { $new }
history-step-removed = 已移除 { $file }
history-step-added = 已添加 { $file }



history-files = { $act ->
        [updated] 已更新
        [added] 已安装
        [removed] 已移除
        [off] 已关闭
        [on] 已启用
       *[changed] 已修改
    }：{ $what }

history-trim = 修剪世界“{ $world }”

history-settings = 修改了模组设置：{ $n } 个文件
history-options = 修改了游戏设置
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = 修改了{ $what }
history-launcher = 修改了启动器里的配置

history-world = { $act ->
        [added] 添加了世界“{ $name }”
        [removed] 移除了世界“{ $name }”
       *[changed] 用副本恢复了世界“{ $name }”
    }

history-mixed = 修改了 { $n } 个文件：{ $parts }

history-undone = 已恢复原样：{ $what }



history-what-files = { $kind ->
        [mod] { $n } 个模组
        [pack] { $n } 个资源包
        [shader] { $n } 个光影
        [plugin] { $n } 个插件
       *[datapack] { $n } 个数据包
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } 个模组
        [pack] { $n } 个资源包
        [shader] { $n } 个光影
        [plugin] { $n } 个插件
       *[datapack] { $n } 个数据包
    }：{ $names }

history-what-file = { $kind ->
        [mod] 模组
        [pack] 资源包
        [shader] 光影
        [plugin] 插件
       *[datapack] 数据包
    }“{ $name }”

history-what-settings = 模组设置（{ $n } 个文件）
history-what-options = 游戏设置
history-what-launcher = 启动器里的配置

history-what-world = 世界“{ $name }”

history-what-mixed = { $n } 个文件（{ $parts }）

history-part-mods = 模组
history-part-packs = 资源包
history-part-shaders = 光影
history-part-datapacks = 数据包
history-part-plugins = 插件
history-part-worlds = 世界
history-part-settings = 模组设置
history-part-options = 游戏设置
history-part-launcher = 启动器
history-part-other = 其他文件



history-undo-what = { $what }（{ $ago }）
history-undo-note = 这次改动之后出现的文件也不会被删除：它们也会放进副本，之后还能恢复。



history-delete-ask = 永久删除这个副本（{ $size }）？
    .text = 模组、世界和设置本身不会变。但这次改动将再也无法恢复。
history-delete-shared = 永久删除这个副本（可腾出 { $size }）？
    .text = 它的部分文件也在 { $when } 的记录里：那些文件会留在那边，那条记录仍然可以恢复。模组、世界和设置本身不会变。但这次改动将再也无法恢复。
history-delete-go = { common-delete-forever }

history-unfinished = 未完成：更改进行到一半时 Modivi 被关闭了。“{ history-undo }”也会去掉已经装上的部分。

history-bulk-hint = ——勾选后可以一次恢复多条，或删掉它们的副本

history-bulk-undo = 恢复原样（{ $n }）
    .tip = 把勾选的改动从新到旧逐条恢复

history-bulk-delete = 删除副本（{ $n }）
    .tip = 永久删除勾选改动的副本。删掉后，这些改动就再也无法恢复。

history-undo-many = 把 { $n } 次改动恢复原样？
    .note = 会从新到旧逐条恢复。只要有一条没能完整恢复，其余的我就不碰，免得文件混在一起。这些改动之后出现的文件也不会被删除：它们也会放进副本。

history-undo-task = 恢复原样：{ $what }

history-delete-many = 永久删除 { $n } 次改动的副本，腾出 { $size }？
    .text = 模组、世界和设置本身不会变。但这些改动就再也无法恢复了。
    .shared = 其中一部分文件也在别的记录里：那里会留着，那些记录仍然可以恢复。模组、世界和设置本身不会变，但这些改动就再也无法恢复了。

history-newer-change = 部分文件后来又有改动。只恢复旧副本可能会在游戏中留下两个版本。

history-instance-limit = 实例记录将从 Modrinth App 中消失。再次撤销只能恢复文件。

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } 从 { $from } 到 { $to }
# The game's memory in GB, before and after.
history-said-memory = 游戏内存从 { $from } GB 到 { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = { $names } 的设置
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = { $name } 的设置 — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = 游戏设置 — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }：{ $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = 模拟距离
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = 已恢复之前的版本：{ $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = 原因：{ $why }
