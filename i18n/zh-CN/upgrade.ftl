
upgrade-loading = 正在查看出了哪些游戏版本……

upgrade-error = 没能得到版本列表：{ $error }


upgrade-newest = 你已经是最新的游戏版本了（{ $version }）——不用检查。

upgrade-target = 新版本：

upgrade-check = 检查

upgrade-snapshots = 显示测试版本

upgrade-snapshots-tip = 快照和预发布版：它们在正式版之前发布

upgrade-ok = 可以换到 { $version } 了

upgrade-ok-text = 有 { $out } 个模组已经有适用于它的版本{ $likely ->
        [0] {""}
       *[other] ，其余 { $likely } 个多半不用改也能运行
    }。

# In place of it when there are no mods.
upgrade-ok-none = 这个游戏里没有模组，没有需要检查的。
upgrade-wait = Minecraft { $version } 的模组还没有全部准备好

upgrade-wait-text = { $all } 个模组里已有 { $out } 个出了新版本{ $likely ->
        [0] {""}
       *[other] ，另外 { $likely } 个多半不用改也能运行
    }。还有 { $wait } 个模组暂时不能运行：可以等一等——也可以不带它们先换过去，我会把它们关掉。

upgrade-go-title = 换到 { $version }

upgrade-go-about = 我会更新已经出了新版本的，关掉在新版本里不能运行的，并切换启动器。我会先给你看，再问你；一个按钮就能恢复。

upgrade-go-no-loader = { $loader } 还没有 { $version } 的版本——暂时不能换。

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Modivi 只能用一个按钮切换装有 Fabric 或 Quilt 的游戏，而这个游戏没有模组加载器。直接在启动器里选择 { $version } 就行。
upgrade-go-only-fabric-quilt = 我只会用一个按钮切换 Fabric 和 Quilt 的游戏。
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = 这个游戏版本看起来是手动设置过的。我不会自己切换它，否则加进去的内容会丢失。{ $loader } 的安装程序会在启动器里另外加一个新版本，这个版本会保留。
upgrade-go-theirs = 这个游戏的版本由 { $launcher } 更改，在实例设置里。之后可以在这里更新适用于新版本的模组。要在旁边装一个新的，也在那里做。

upgrade-go-prism = 这个实例的版本由 { $launcher } 自己更改。不过 Modivi 可以在旁边装一个新的，带上 { $version } 和你的模组。
upgrade-go-beside = { beside-way }……
upgrade-go = 换到 { $version }……

upgrade-bar-tip = 绿色的已经出了新版本，蓝色的多半能运行，橙色的暂时不行，灰色的不知道

upgrade-library = 前置库
upgrade-held = 需要 { $library }，它还没出

upgrade-version = 版本 { $version }

upgrade-packs = 资源包：{ $all } 个里有 { $ok } 个出了新版本（资源包不更新也常常能用）。

upgrade-shaders = 光影：{ $all } 个里有 { $ok } 个出了新版本（光影不更新也常常能用）。

upgrade-ready-out = 已经出了
    .sub = 有对应版本
    .about = 已经出了：它们有支持新游戏版本的版本

upgrade-ready-likely = 多半能运行
    .sub = 不用改也能运行
    .about = 多半能运行：作者没有禁止新版本，但不能保证

upgrade-ready-not-yet = 还没有
    .sub = 暂时不能运行
    .about = 还没出：暂时不能运行，要等新版本

upgrade-ready-unknown = 不知道
    .sub = Modrinth 上没有
    .about = 不知道：它们不在 Modrinth 上——请去作者的网站查一查

upgrade-switch = 换到 Minecraft { $mc }？
    .ok = 换到 { $mc }

upgrade-switch-test = 这是游戏的测试版：里面常有错误，而且很少有模组支持它。

upgrade-switch-worlds = { $place }中有一些模组的东西，而这些模组还没有适用于 { $mc } 的版本。在它们出来之前，别在新版本里进入那里，否则那些东西会永久消失。

upgrade-switch-up = 更新
    .card = 个要更新
    .short = 有对应版本
    .about = 我会从 Modrinth 下载适用于 { $mc } 的版本。旧文件会放进备份。

upgrade-switch-keep = 保留
    .card = 个保留
    .short = 多半能运行
    .about = 这些模组我不动——每个后面都写了原因。它们多半能照常运行，但不能保证。

upgrade-switch-off = 关闭
    .card = 个要关闭
    .short = 暂时不能运行
    .about = 它们还没有新版本，旧版本在新游戏里不能运行。文件会留着：等新版本出来再启用。如果取消勾选，这个模组会保持启用——游戏多半会打不开。

upgrade-switch-kept = { $name }——{ $why }
upgrade-switch-held = { $name }——需要 { $library }，它还没出
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version }——新模组，没有它就用不了：{ $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = 没有完全检查，文件的一部分没能提前读取：{ $names }

upgrade-step-worlds =
    复制
    世界
    .tip = 换版本之前，我会给勾选的世界做副本。只要有一个没做成，就不会开始换。
upgrade-step-loader =
    { $name } { $loader }
    适用于 { $mc }
    .tip = 我会装上适合新版本的模组加载器，并让启动器里你的配置改用它。内存和其他设置会保留。

upgrade-step-mods =
    更新并
    关闭模组
    .tip = 新版本只从 Modrinth 下载，并且会先检查。我不会删除任何东西：旧文件放进备份，关闭的模组留在文件夹里。

upgrade-step-play =
    点“开始游戏”——
    启动器下载游戏
    .tip = 你点“开始游戏”后，启动器会下载 { $mc } 游戏本体。需要几分钟。

upgrade-step-undo =
    改主意了——
    点“恢复”
    .tip = 在“{ history-title }”里一个按钮就能全部恢复。已经在新版本里打开过的世界，会用换版本之前做的副本恢复。

upgrade-window-how = 过程是这样的

upgrade-window-mods = 模组会怎么处理


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
