# Texts of src/own_server/: "我的服务器", a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client (客户端), its mods the client pack
# (客户端整合包); a mod is client-only, server-only or needed on both (MC百科's «运行环境»). 服务端 is the server
# side of a mod and the server's files, 服务器 is the server itself.
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

own_server-title = 我的服务器
own_server-about = 这台电脑上某个文件夹里的服务器：Modivi 会把它的模组和客户端整合包对比，帮你同步。
own_server-empty = 把你的服务器文件夹告诉 Modivi
    .text = 这里有 [server.properties](term-properties)、mods 文件夹和启动文件。Modivi 会将检查结果保存在 modivi 文件夹中，不会启动服务器。
own_server-add-first = 选择服务器文件夹
own_server-add = 添加服务器
    .tip = 再选一个服务器文件夹
own_server-forget = 从列表里移除
    .tip = 服务器只会从这个列表里消失。它的文件夹和文件都保持原样。
own_server-pick = 你的服务器在哪里？
own_server-reading = 正在读取服务器文件夹……
own_server-checking = 正在检查服务器的模组……
own_server-gone = { $folder } 里已经没有服务器了：文件夹被移走或删除了。

own_server-is-game = 这是游戏的文件夹，不是服务器的
    .text = { $folder } 里放的是客户端文件。要选服务器，请选放着 [server.properties](term-properties) 的文件夹。
own_server-as-game = 当作游戏打开
own_server-not-server = 这里没有服务器
    .text = { $folder } 里既没有 [server.properties](term-properties)，也没有服务器会生成的文件。请选用来启动服务器的文件夹。
own_server-both = 这里既有游戏，也有服务器
    .text = { $folder } 里既有客户端的文件，也有服务端的文件。要把这个文件夹当作服务器打开吗？
    .ok = 当作服务器打开

own_server-on = 运行中
own_server-off = 已关闭
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = 没有模组的 Minecraft { $mc }
own_server-runs-unknown = { $engine } · 没能查到游戏版本
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = 服务器没有[模组加载器](term-loader)：模组会留在文件夹里，但不会生效。
own_server-answers = 服务器在 [{ $address }](term-address) 回应了：{ $max } 名玩家中有 { $online } 名在线
    .note = 服务器运行时，Modivi 不会改它的文件。查看和对比还是可以的。
own_server-held = 服务器正在运行：它的文件被占用了
own_server-silent = [{ $address }](term-address) 没有人回应：服务器已关闭
own_server-eula-none = 这个服务器还从来没启动过。第一次启动时，它会生成 eula.txt 文件，然后马上停下来：这是在请你接受 [EULA](term-eula)（Minecraft 最终用户许可协议）。
own_server-eula-false = 只要 eula.txt 里没有写 eula=true，服务器就不会启动。写上就表示接受了 [EULA](term-eula)。请先读一读协议，如果同意，就自己改：Modivi 不会替你接受。
own_server-eula-read = 阅读 EULA
own_server-eula-open = 打开 eula.txt
    .tip = 文件会在文字程序里打开：把里面的 false 改成 true，然后保存
own_server-again = { common-check-again }
    .tip = 再读一遍服务器文件夹，并问问服务器有没有在运行
own_server-world = 打开世界
    .tip = 这个服务器的世界地图、玩家和他们的进度。这里只能查看世界：Modivi 不会改动其中任何内容。
own_server-folder = 打开文件夹
own_server-history = { history-title }
    .tip = Modivi 在这个服务器上改过什么。每个改动都能恢复。
own_server-problems = 哪些东西妨碍了服务器（{ $n }）

own_server-verdict-in = [客户端整合包](term-client-pack)和服务器一样：用它的玩家可以进来
own_server-verdict-maybe = 模组是一样的，但有 { $n } 个模组版本不同：服务器可能不让玩家进
own_server-verdict-out = 用这个[客户端整合包](term-client-pack)进不了服务器
own_server-verdict-game = 服务器的游戏版本或[模组加载器](term-loader)不一样
own_server-count-not-on-server = 客户端整合包里有 { $n } 个模组，服务器上没有
own_server-count-not-mine = 服务器上有 { $n } 个模组，客户端整合包里没有
own_server-count-other = 有 { $n } 个模组版本不同
own_server-mine = 客户端整合包就是你游戏里的模组：{ $game }
own_server-asking-modrinth = 还在问 Modrinth，哪些模组是[仅客户端](term-client-mod)的，哪些是[仅服务端](term-server-mod)的……
own_server-game-apart = 服务器是 { $server }，而客户端是 { $mine }。首先要用同一个游戏版本和同一个[模组加载器](term-loader)：别的版本的模组在那里运行不了。
own_server-loader-where = Modivi 不会改服务器的加载器。它要用 { $engine } 网站上的服务端安装程序来安装。
own_server-loader-none = 服务器没有[模组加载器](term-loader)。它要用服务端安装程序来安装，比如 Fabric 网站上的。Modivi 不会碰它。
own_server-to-server = 同步到服务端
    .tip = 把客户端整合包里服务器需要的模组放到服务器上，把版本不同的换成你的，再把仅客户端的模组拿掉。我会先给你看一个带勾选框的列表。
    .ok = 同步
    .note = 我会改服务器文件夹“{ $name }”里的东西。所有被替换或拿掉的东西都会放进副本：可以在这个服务器的“{ history-title }”里恢复。
own_server-to-game = 从服务端获取
    .tip = 把服务器上有、客户端里没有的模组以及它们的新版本放进客户端。我会先给你看一个带勾选框的列表。
    .ok = 获取
    .note = 我会从服务器文件夹“{ $name }”里拿模组，放进你的游戏。可以在“{ history-title }”里恢复。
own_server-share = 分享客户端整合包
    .tip = 把客户端整合包用文件、图片或 Wi-Fi 给玩家。如果和服务器一样，玩家用它就能进来。
own_server-nothing = 没什么要改的：本来就一样了
own_server-running = 服务器“{ $name }”正在运行
    .ok = { own_server-again }
    .note = 服务器运行时不会改模组：它占着这些文件，新模组也要重启后才有用。请先关掉服务器，再点“{ own_server-again }”。

own_server-group-both = 客户端和服务端都需要（{ $n }）
    .text = 这些模组在[客户端](term-client)和服务器上必须是同一个版本，不然服务器不让玩家进。
own_server-group-server = 仅服务端模组（{ $n }）
    .text = [仅服务端模组](term-server-mod)只在服务器上运行：客户端里没有它们，这很正常。
own_server-group-game = 仅客户端模组（{ $n }）
    .text = [仅客户端模组](term-client-mod)只在游戏里运行：服务器用不着它们。
own_server-group-unknown = 运行环境未说明（{ $n }）
    .text = Modrinth 不认识这些模组，模组自己也没写[运行环境](term-side)。请你自己决定。
own_server-group-notes = 仅供参考（{ $n }）
own_server-row-other = { $name }：客户端是 { $mine }，服务器是 { $theirs }
own_server-row-not-on-server = { $name }——服务器上没有
own_server-row-not-mine = { $name }——客户端里没有
own_server-row-same = 一样（{ $n }）：{ $names }
own_server-row-extra = { $name } 是服务器上的[仅客户端模组](term-client-mod)：它可能让服务器启动不了
own_server-row-skipped = { $name } 是服务器上的[仅客户端模组](term-client-mod)：服务器不会加载它，可以移除
own_server-row-unsure-mine = { $name }——客户端里有，服务器上没有
own_server-row-unsure-theirs = { $name }——服务器上有，客户端里没有

own_server-group-put = 放到服务器上
own_server-group-swap = 服务器上是别的版本——换成客户端的
own_server-group-extra = 仅客户端模组——从服务器上拿掉
own_server-group-out = 只有服务器上有，但客户端也需要——从服务器上拿掉
own_server-group-unsure = 运行环境未说明——放到服务器上
own_server-group-take = 放进客户端
own_server-group-newer = 服务器上的更新
own_server-group-unsure-game = 运行环境未说明——放进客户端
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
own_server-line-swap = { $name }：从 { $from } 换成 { $to }{ $newer ->
        [theirs] {" "}（服务器上的更新）
       *[no] {""}
    }
own_server-line-newer = { $name }：从 { $from } 换成 { $to }
own_server-line-out = { $name }
own_server-kept = { $name }——仅服务端模组，保留

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = 插件（{ $n }）
own_server-plugins-none = plugins 文件夹里还没有东西。
own_server-plugins-update-all = 全部更新（{ $n }）
    .tip = Modrinth 上适合这个服务器的新版本。我会先告诉你新版本有什么变化。
# The tip of a plugin's switch.
own_server-plugin-is-on = 插件已启用。关闭的插件仍留在文件夹里，只是服务器不会加载它。
own_server-plugin-is-off = 插件已关闭。打开后，服务器下次启动时会加载它。
# Under a plugin's name, after its version.
own_server-plugin-for-paper = 仅限 Paper
own_server-plugin-not-on-modrinth = Modrinth 上没有
own_server-plugin-settings = 设置
# $version: the new version.
own_server-plugin-update = 更新到 { $version }
own_server-settings = 服务器设置
    .tip = 服务端配置文件（server.properties）和服务器的其他设置文件，与模组设置在同一个窗口里
    .mods = 服务端配置文件（server.properties）和服务器模组在 config 文件夹里的设置，与游戏模组设置在同一个窗口里
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = 这不是插件
own_server-plugin-is-mod = 这是模组，不是插件：Paper 和 Spigot 不运行模组
own_server-plugin-broken = 它的 plugin.yml 读不出来
# $file: the file; $why: one of the three above.
own_server-plugin-bad = plugins 文件夹里有“{ $file }”：{ $why }。它多半不该放在那里。
own_server-plugin-twice = 插件“{ $name }”放了两份。服务器只会加载一份，最好把旧的拿掉。
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = 插件“{ $name }”需要插件“{ $dep }”，但没有找到。没有它，“{ $name }”无法启动。
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = “{ $name }”是为 Minecraft { $api } 及更新版本做的，而服务器是 { $mc }。服务器不会加载它。
own_server-plugin-paper-only = “{ $name }”只能在 Paper 上运行，而这个服务器是 Spigot。
