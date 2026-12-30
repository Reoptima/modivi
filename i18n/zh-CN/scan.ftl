scan-profile-plain = { $mc }——无模组

scan-profile = { $mc }——{ $loader } { $version }

scan-loader-none = 无模组游戏

scan-file-not-pack = 这不是资源包

scan-file-broken = 文件已损坏
# Temporary read failure during a scan, also shown when sharing.
scan-unread = 无法读取 { $file }。请稍后重新检查。
scan-unread-short = 暂时无法读取文件

scan-file-not-resourcepack = 这不是资源包（也许是个压缩包，里面装着别的包）

scan-file-not-shader = 这不是光影

scan-file-not-datapack = 这不是数据包
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = 这是 Paper 和 Spigot 服务器用的插件，不是模组

scan-folder-mods = 模组

scan-folder-packs = 资源包

scan-folder-shaders = 光影

scan-folder-datapacks = 数据包
scan-folder-plugins = 插件

scan-folder-world = 世界“{ $world }”的数据包

scan-fix-remove = 移除

scan-fix-remove-old = 移除旧的

scan-fix-remove-name = 移除“{ $name }”

scan-fix-update = 更新“{ $name }”

scan-fix-loader = 把 { $loader } 更新到 { $version }

scan-fix-download = 下载“{ $name }”

scan-fix-replace = 换成 { $version }

scan-library-off = 其他模组需要的“{ $name }”已关闭。
scan-library-choice = 无法为“{ $mod }”选择模组。请检查列表中已关闭的模组。
scan-enable-changed = 无法启用模组。请重新检查游戏和文件。
scan-fix-enable = 启用“{ $name }”
scan-fix-off = 关闭“{ $name }”
scan-fix-keep-on = 保持启用

scan-fix-config-back = 恢复原样

scan-fix-config-reset = 重置设置

scan-loader-new = { $loader } 出新版本 { $version } 了（你现在是 { $have }）。不一定要更新，但有些新模组需要它。
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = { $loader } 出新版本 { $version } 了（你现在是 { $have }）。这个游戏版本看起来是手动设置过的。为了不丢掉加进去的内容，Modivi 不会改动它：官网的安装程序会在旁边装一个新版本，里面没有这些内容。不一定要更新，但有些新模组需要它。

scan-loader-new-other = { $loader } 出新版本 { $version } 了（你现在是 { $have }）。它由 { $launcher } 安装：可以在实例设置里更新。不一定要更新，但有些新模组需要它。
scan-loader-new-server = { $loader } 出新版本 { $version } 了（服务器现在是 { $have }）。可以用当初装服务器的同一个安装程序来更新。不一定要更新，但有些新模组需要它。

scan-stray = “{ $folder }”文件夹里有“{ $file }”——游戏看不到这种文件。它多半是多余的。
scan-nested = “{ $mods }”里的“{ $folder }”文件夹中有 { $n } 个模组——游戏不会从“{ $mods }”里的文件夹加载模组。

scan-config-broken = “{ $name }”的设置损坏了（文件“{ $file }”，第 { $line } 行）。游戏可能因此启动不了。

scan-config-broken-file = 设置文件“{ $file }”损坏了（第 { $line } 行）。游戏可能因此启动不了。

scan-twice = “{ $name }”装了两次。游戏只会用其中一份——最好把旧的移除。

scan-not-a-mod = “{ $file }”看起来不是模组——游戏不会加载它。

scan-not-a-mod-why = “{ $file }”看起来不是模组——游戏不会加载它（{ $why }）。

scan-wrong-loader = “{ $name }”是为 { $wants } 制作的，无法在所选游戏版本的 { $have } 上运行。
# Multiple loaders and no reliable last launch.
scan-choose-game = 无法确定上次玩的是哪个版本。请在窗口顶部选择游戏版本来检查模组。

scan-server-only = “{ $name }”只给服务器用——在普通游戏里它什么也不做。
scan-client-only = “{ $name }”是仅客户端模组：服务器上用不着它，还可能让服务器启动不了。
scan-client-skipped = “{ $name }”是仅客户端模组：服务器不会加载它。它不碍事，但在这里用不着，可以移除。

scan-dep-missing = “{ $name }”还需要另一个模组：“{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}（版本 { $rule }）
    }，但是没有找到它。{ $search ->
        [failed] {" "}在 Modrinth 上没能找到它，请按名字自己搜一搜。
        [unfit] {" "}Modrinth 上没有适合你的游戏的版本。
       *[other] {""}
    }

scan-wrong-game = “{ $name }”是为另一个游戏版本做的（需要 { $rule }，你的是 { $have }）。

scan-dep-version = “{ $name }”需要另一个版本的“{ $dep }”：需要 { $rule }，现在是 { $have }。{ $installer ->
        [yes] {" "}请用它自己的安装程序更新 { $dep }。
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = “{ $name }”只能配合另一个版本的“{ $mod }”使用：它需要 { $rule }，而其他模组适用 { $other }。与它们一起时无法启动。
scan-dep-optional = “{ $name }”并不支持“{ $dep }”的所有版本：可用的是 { $rule }，现在是 { $have }。两个放在一起，游戏无法启动。

scan-rule-or = {" "}或{" "}

scan-breaks = “{ $name }”和“{ $other }”不能一起用——作者是这么写的。请只留一个。

scan-conflicts = “{ $name }”和“{ $other }”一起用可能出问题——作者是这么写的。

scan-incompatible = “{ $name }”和“{ $other }”不能一起用（Modrinth 上是这么写的）。请只留一个。
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] “{ $name }” { $version } 使用了“{ $other }” { $new } 版本中没有的部分。
   *[0] “{ $name }” { $version } 使用了“{ $other }” { $new } 版本中没有的部分，可能无法正常工作。
}

scan-unused-library = “{ $name }”是给其他模组用的前置库，但现在没有模组需要它。可以把它移除。

scan-bad-file = “{ $folder }”文件夹里有“{ $file }”：{ $problem }。

scan-datapack-format = 世界“{ $world }”里的数据包“{ $name }”是为另一个游戏版本做的——可能不能用（格式 { $lo }–{ $hi }，需要 { $want }）。

scan-pack-format = { $state ->
        [on] 游戏认为资源包“{ $name }”是为另一个版本做的，所以启动时会把它关掉。可以让它保持启用，但有些图片可能显示不对
       *[off] 资源包“{ $name }”是为另一个游戏版本做的——有些图片可能显示不对
    }{ $told ->
        [no] {""}
       *[yes] （格式 { $lo }–{ $hi }，需要 { $want }）
    }。

scan-pack-missing = 资源包“{ $name }”在游戏里已启用，但它的文件不存在。游戏启动时会自己把它从列表里去掉。

scan-project-gone = 模组“{ $name }”整个从 Modrinth 消失了，可是以前它在那里。有时是因为发现模组里有病毒，也可能只是作者自己删掉了。在弄清楚原因之前，最好把它移除。

scan-version-gone = 你用的“{ $name }”这个版本已经从 Modrinth 上撤下了。通常撤下的是旧版本，但有时是带病毒的版本。最好换一个别的版本。

scan-unknown-origin = 不知道模组“{ $name }”是从哪来的：Modrinth 上没有这个文件。是你自己从 CurseForge、GitHub 或作者的网站下载的吗？那就没问题。不记得了——最好移除。

scan-world-lacking = 你在{ $place }里玩的时候装着模组“{ $name }”，但现在{ $state ->
        [off] 它被关掉了
       *[missing] 它不在了
    }。如果没有它就进入那里，里面属于它的东西会永久消失。

scan-overlap = “{ $pack }”替换了“{ $other }”里的 { $n } 张图片。这很正常——资源包本来就是这样工作的。

scan-keep-fits = 这个版本对新版本也适用

scan-keep-likely = 多半不用改也能运行

scan-keep-unknown = Modrinth 上没有它——请去作者的网站查一查
