versions-title = “{ $name }”的版本

versions-hint = 点一个版本，就能看到它有什么新内容。如果新版本有毛病，可以换回上一个。
    .new = 点一个版本，看看里面有什么新内容。“推荐”是“{ catalog-install }”按钮会装的那个。

versions-changes = { $version } 的变化
versions-author = 来自作者的更新说明
versions-pending = 替换前，Modivi 会检查文件和已启用的模组。
versions-choose = 选择 { $version }……
versions-loading = 正在查看有哪些版本……

versions-failed = 没能完成：{ $error }

versions-none = Modrinth 上没有适合你游戏的版本。

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = 即使检查没有发现问题，某些模组也可能无法与旧版本一起使用。
versions-unknown-file = 无法在 Modrinth 上核实“{ $name }”。未完成检查，无法替换模组。
versions-unchecked = 无法确认兼容性。请检查与 Modrinth 的连接、游戏版本、模组变体和更新频道。文件未被替换。
versions-changed = 游戏或文件已更改。请重新检查并再次选择版本。
versions-requires = { $what ->
        [version] “{ $name }”需要模组“{ $mod }”的 { $version } 版本。
        [other] “{ $name }”需要模组“{ $mod }”的特定版本，但未能查到是哪个版本。
        [mod] “{ $name }”需要模组“{ $mod }”，但已启用的模组中没有它。
       *[nothing] “{ $name }”还需要 Modrinth 上的另一个模组，但未能查到它的名称。
    }

versions-newer = 比你的新 · { $n }

versions-now = 当前使用

versions-older = 更旧的

versions-beta = 测试版
    .tip = 试用版本：作者还在检查，可能会出毛病。

versions-alpha = 早期版
    .tip = 早期试用版本：作者才刚开始检查，可能经常出毛病。

versions-row = { $version }{ $tag }，{ $date }

versions-brings = 更新到 { $version } 会多出什么

versions-takes = 换回 { $version } 会少掉什么

versions-own = { $version } 有什么新内容

versions-is-now = 当前用的就是这个版本

versions-update = 更新到 { $version }

versions-back = 恢复到 { $version }……
    .tip = 现在用的版本会放进备份，可以在“{ history-title }”里换回来

versions-pin = 固定住，让“{ pages-update-all }”不去动它

versions-all = 适合你的游戏

versions-variants = { $n } 种

versions-advised = 推荐

versions-variant = 种类
    .pick = 这个版本有好几个文件。选一个来装：Modivi 不知道你需要哪一个。
    .switch = 装“{ $variant }”这一种

versions-install = 装这个版本

versions-hold = 不要自动更新
    .tip = { care-pin-tip } { care-pin-update-tip }
