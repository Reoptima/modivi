# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = “{ $name }”的设置
settings-mod-about = 和模组自己的设置一样。保存过的内容都可以在“{ history-title }”里恢复。
settings-server-about = 服务器上的设置文件。保存过的内容都可以在这个服务器的“{ history-title }”里恢复。
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = 服务器和它的模组的设置文件。已损坏的排在最前面：它们可能让服务器启动不了。保存过的内容都可以在这个服务器的“{ history-title }”里恢复。
settings-shader-title = 光影“{ $name }”
settings-shader-about = 和 Iris 里的设置一样。用这个光影启动游戏后生效。
settings-all-title = 模组设置
settings-all-about = 所有模组的设置文件和光影。损坏的排在最上面：它们可能让游戏启动不了。
settings-search = 查找设置
settings-loading = 正在读取设置……
settings-save = 保存
    .tip = 先显示会改什么。旧文件会放进备份，可以还原。
settings-undo = 撤销更改
    .tip = 全部恢复成文件里现在写的样子
settings-undo-ask = 撤销更改吗？
    .text = 全部会恢复成文件里现在写的样子。
    .stay = 保留更改
settings-changed = 改了 { $n } 项设置，还没有保存
settings-changed-some = 有还没保存的更改
settings-defaults = 重置
    .tip = 把光影的所有设置恢复成作者原本的样子

settings-leave = 保存更改吗？
    .text = 设置已经改过，但还没有保存。
settings-leave-drop = 不保存
settings-leave-stay = 取消

settings-check = 看看会改什么
    .text = 都对吗？如果有东西不小心动了，点旁边的“还原”。
settings-check-warn = 如果数值不合适，模组或光影可能会坏掉，游戏可能打不开。那时可以在“{ history-title }”里恢复。
settings-check-wait = 等几秒，看看列表：也许有东西不小心改了
settings-check-back = 返回设置
    .tip = 先什么都不保存
settings-check-keep = 还原
    .tip = 保持原样：{ $value }
settings-check-new = 新设置：{ $value }
settings-check-gone = 已从文件中去掉，原来是：{ $value }
settings-check-text-only = “{ $file }”中的文本已更改。

settings-none = 这个模组没有 Modivi 能修改的设置文件。
settings-nothing-found = 什么也没找到。
settings-key-tip = 在文件中：{ $key }
settings-tip-range = 可以从 { $from } 到 { $to }
settings-tip-default = 默认：{ $value }
settings-default = 默认
    .tip = 恢复成模组原本的值：{ $value }
settings-on = 开
settings-off = 关
settings-more = 再显示 { $n } 项
settings-as-text = 以文本显示
    .tip = 按原样显示整个文件，并手动修改
settings-as-list = 以列表显示
settings-file-gone = 这个文件还不存在：游戏启动时模组会重新写出它。
settings-locked = Modivi 不修改这个文件：里面的字是用旧方式保存的，保存时会变成乱码。
settings-only-lists = 这里只有列表。以文本打开文件就能修改。
settings-not-sure = Modivi 不能完全读懂这个文件：只能以文本方式修改，Modivi 也不会检查其中的错误。
settings-text-ok = 没有错误
settings-text-bad = 第 { $line } 行有错误：{ $why }。

settings-broken-title = 这个文件损坏了
settings-broken-text = 第 { $line } 行有错误：{ $why }。文件保持这样的话，游戏可能启动不了。
settings-back-good = 恢复原样
    .tip = 放回这个文件最后一个完好的副本——这些副本是 Modivi 自己保存的
settings-reset = 重置
    .tip = 把文件移进备份：游戏启动时，模组会按原本的样子重新写出它。
settings-mend = 手动修改

settings-why-empty = 文件是空的
settings-why-cut = 文件提前结束了，缺少右括号
settings-why-quote = 引号没有闭合
settings-why-comment = 注释没有闭合
settings-why-colon = 设置名后面缺少冒号
settings-why-comma = 两个设置之间缺少逗号
settings-why-extra = 文件结尾后面有多余的内容
settings-why-odd = 有看不懂的内容

settings-shader-none = 这个光影没有自己的设置。
settings-shader-main = 主要
settings-shader-profile = 配置文件
    .tip = 光影作者准备好的成套设置：从最流畅到最好看
settings-shader-own = 自定义

# In place of the lists when there is nothing in them.
settings-all-empty = 还没有设置。模组和游戏一起启动后，才会创建自己的设置文件。
settings-all-broken = 已损坏
settings-all-mods = 模组
settings-all-shaders = 光影
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = 服务器文件
settings-all-other = 其他文件
    .text = 这些文件无法按名称对应到某个模组。
settings-all-files = { $n } 个设置文件
settings-all-broken-pill = 已损坏

settings-rejected = 此值无效，已保留原值。

## File navigation, sources and external changes
settings-unread = 无法读取文件。{ $why }
settings-shader-new = 保存时将创建该文件。
settings-invalid = 请检查值和格式。
settings-source-mod = 作者的语言文件
settings-source-file = 文件中的注释
settings-source-key = Modivi 根据键名生成了名称。
settings-source = 名称来源
settings-tip-text = Modivi 提示 · 以文本形式打开即可查看包含你的修改的文件。
settings-external = 文件已更改或不可用。草稿仍保留在此窗口中。
settings-initial = 打开时
settings-on-disk = 文件中
settings-draft = 草稿中
settings-compare = 比较版本
settings-take-disk = 放弃对此文件的修改
settings-keep-mine = 应用我的值
settings-no-merge = 无法安全合并。放弃草稿前请复制所需文本。
settings-old-copy = 有效副本可能不包含最近的更改。替换前请检查。
settings-files-changed = 已编辑的文件 · { $n }
settings-files-tip = 下一步请选择要保存的文件。其余更改会保留在编辑器中。
