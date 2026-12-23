world_share-title = 连同模组一起分享世界

world_share-about = Modrinth 上的模组以链接的形式放进去——收到文件的人那边会自动下载。其他模组和世界本身都放在文件里。

world_share-none = 还没有世界：先在“单人游戏”里玩一玩。

world_share-measuring = 正在计算大小……

world_share-mods = 这个世界的模组及其所需：{ $n }

world_share-mods-all = 你所有已启用的模组：{ $n }

world_share-unknown = 这个世界没有记住玩的时候用了哪些模组，所以我会放进你所有已启用的模组。

world_share-all = 把我其他已启用的模组也放进去
    .tip = 小地图、提速模组之类：没有它们也能进世界，但有它们玩起来更习惯。

world_share-lacking = 这个世界里也用过这些模组，但你现在没有或者已关闭，所以它们不会放进文件（{ $n }）：{ $names }。

world_share-running = 如果这个世界现在正在游戏里打开着，请先退回主菜单：打开的世界会一直被游戏修改。

world_share-save = 保存到“下载”

world_share-saving = 正在保存：{ $done }/{ $total }

world_share-saved = 好了：“{ $file }”在“下载”里。

world_share-send = 像发其他文件一样把它发出去：用聊天软件或者U盘。收到的人在 Modivi 的“{ sharing-take }”里选中它，或者把它拖进窗口，世界就会出现在“单人游戏”里，勾选之后 Modivi 会装好模组。

world_share-show = 显示文件

world_share-failed = 没能保存世界：{ $error }

world_share-open = { $os ->
    [windows] 它现在正在游戏里打开着。退回主菜单后再试一次。
   *[other] { copies-game-open }
}

world_share-gone = 这个世界已经不在游戏文件夹里了。
world_share-link = 世界文件夹里有一个指向别处的链接：“{ $name }”。这样的世界没法整个取出。

world_share-file = 世界 { $world } { $time }

world_share-summary = 带模组的世界“{ $world }”。用 Modivi 制作

world_share-put = 世界“{ $world }”已放好

world_share-put-skipped = 世界“{ $world }”已放好。跳过的程序：{ $n } 个——世界用不到它们。

world_share-odd = 世界文件有问题，所以不安装
