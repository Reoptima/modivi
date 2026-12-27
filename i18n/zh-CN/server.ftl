server-title = 检查服务器

server-about = 我会像游戏自己那样，询问你游戏里服务器列表（“多人游戏”）中的服务器，以及你输入地址的服务器。只在这个窗口打开时询问。
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = 服务器地址
    .hint = 服务器地址：play.example.org 或 192.168.1.5
    .check = 检查

server-empty = 游戏里还没有服务器。

server-empty-how = 在上面输入地址，或在游戏里添加服务器：点“多人游戏”，再点“添加服务器”。然后在这里点“{ common-check-again }”。

server-asking = 正在询问服务器……

server-again = { common-check-again }
    .tip = 重新询问所有服务器，也重新读取服务器列表。

server-verdict-in = 能进

server-verdict-version = 版本合适

server-verdict-maybe = 可能进不去

server-verdict-out = 进不去

server-verdict-gone = 没有回应

server-no-name = 没有这个地址。看看游戏里写得对不对。

server-closed = 服务器没有回应：它关着，或者地址、[端口](term-port)不对。

server-silent = 这个地址上有东西，但它的回答不像 Minecraft 服务器。

server-same-game = 游戏版本一样：{ $version }。
    .named = 游戏版本一样：{ $version }（{ $server }）。

server-other-game = 服务器是 { $theirs } 版本，你的是 { $mine }。游戏会说“版本不兼容！”：你需要和服务器一样的版本。
    .unnamed = 服务器是另一个游戏版本，你的是 { $mine }。游戏会说“版本不兼容！”：你需要和服务器一样的版本。

server-players = 正在玩：{ $online }/{ $max }。
    .only = 正在玩：{ $online }。
    .hidden = 服务器没有说有多少人在玩。

server-players-names = 正在玩：{ $online }/{ $max } —— { $names }。
    .only = 正在玩：{ $online } —— { $names }。

server-full = 服务器满了：有人离开后就能进。

server-other-loader = 服务器上是 { $theirs } 的模组，而你的是 { $mine }：用这样的模组进不去。

server-mods-none = 服务器上没有游戏这边也需要的模组。

server-mods-same = 服务器的模组你都有，版本也一样（{ $n }）。

server-mods-missing = 服务器上有、你却没有的模组（{ $n }）：{ $names }。

server-get = 安装缺少的（{ $n }）
    .tip = 我会在 Modrinth 上找这些模组，版本和服务器一样，然后问你要装哪些。

server-get-looking = 正在 Modrinth 上找……
server-refused = 上次服务器没让你进去：缺少 { $n } 个模组
server-refused-get = 安装
    .tip = 在 Modrinth 上找这些模组适合你游戏的版本，并询问要安装哪些

server-mod-other = { $name }：服务器上是 { $theirs }，你的是 { $ours }。

server-mod-versions = 其他版本
    .tip = 这个模组的所有版本：可以装服务器上的那个。

server-mods-cut = 服务器没有发来完整的模组列表：太长了。我检查了收到的部分。

server-neoforge = 服务器用的是 NeoForge：它不会事先说有哪些模组。我只检查了游戏版本。模组列表通常在服务器的网站上，或者可以问服务器主人。

server-no-mods = 服务器不说它有哪些模组：普通服务器和 Fabric 服务器都是这样。我只检查了游戏版本。模组列表通常在服务器的网站上，或者可以问服务器主人。

server-ms = 响应：{ $ms } 毫秒

server-get-title = 为服务器“{ $server }”安装模组吗？
    .ok = 安装

server-get-note = 模组只从 Modrinth 下载，并且每个文件都会核对。

server-group-same = 你没有——从 Modrinth 下载和服务器一样的版本

server-group-near = Modrinth 上没有这个版本——装别的版本吗？用它服务器可能不让你进。
server-group-newest = 进服务器缺少的：适合你游戏的最新版本

server-get-line = { $name } { $version }

server-near-line = { $name }：服务器上是 { $theirs }，Modrinth 上有 { $ours }

server-get-not-found = Modrinth 上没有找到适合你游戏的（{ $n }）：{ $names }。问问服务器主人去哪里下载：很多服务器都有自己的整合包文件。如果现在没有网络，过一会儿再试。

server-get-none = Modrinth 上没有找到适合你游戏的这些模组。向服务器主人要整合包文件吧。
