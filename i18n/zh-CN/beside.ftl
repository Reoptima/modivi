beside-way-move = 切换
    .about = 这个游戏本身会变成 { $to }。改主意了，按一个按钮就能恢复。
beside-way = 装在旁边
    .about = { $from } 保持原样，{ $to } 会成为有自己文件夹的单独配置。
beside-title = 把 Minecraft { $to } 装在旁边？
beside-worlds = 把世界复制到新游戏里
    .about = 它们在 { $from } 里保持原样。之后就是不同的世界：在一个里建的东西，不会出现在另一个里。
beside-reading = 正在查看世界和设置……
beside-lost = 在世界{ $worlds }的副本里，来自{ $mods }的东西会消失：{ $n ->
        [1] 这个模组
       *[other] 这些模组
    }还没有适用于 { $to } 的版本。
beside-takes = 还要从 { $from } 带什么
beside-take-own = 游戏设置和服务器列表
beside-take-mods = 模组设置
beside-take-packs = 资源包和光影：{ $n }
beside-take-marks = 模组的地图、标记和原理图
beside-down = 下载
    .about = 有适用于 { $to } 的版本
beside-keep = 复制
    .about = 多半能运行
beside-gone = 不装
    .about = 还没有 { $to } 的版本
beside-names = { $names }。
beside-gone-names = { $names }。{ $n ->
        [1] 它
       *[other] 它们
    }会留在 { $from } 里。
beside-wait = 等它们：出来后会显示在“{ main-nav-home }”
beside-room = 一共最多占用 { $need }，磁盘还有 { $free } 可用
beside-short = 一共最多占用 { $need }，磁盘还缺 { $lack }。取消勾选不需要的东西，或者腾出空间。
beside-close-game = 请先关掉游戏。
beside-rest = 模组和设置
beside-carried = 已从 { $version } 复制所有勾选的内容
beside-made = Minecraft { $to } 已装在 { $from } 旁边
beside-made-official = Minecraft 启动器里多了配置“{ $name }”。第一次点“开始游戏”时，启动器会自己下载游戏。
beside-made-theirs = { $launcher } 里多了实例“{ $name }”。第一次启动时会自己下载游戏。
beside-made-mods = 里面有 { $n } 个模组{ $own ->
        [yes] 和你的游戏设置。
       *[no] 。
    }
beside-made-worlds = 已复制世界{ $names }。
beside-made-old = { $from } 没有变：模组、设置和世界都和原来一样。
beside-made-failed = 有 { $n } 个模组没下载成功。可以在“{ queue-title }”里点“{ ui-retry }”继续下载。
beside-made-gone = 还没有 { $to } 版本的：{ $names }。新游戏里没有{ $n ->
        [1] 它
       *[other] 它们
    }{ $wait ->
        [yes] ，出来后会显示在“{ main-nav-home }”。
       *[no] 。
    }
beside-made-now = Modivi 现在显示的是 { $from }。随时可以切换：在“{ main-nav-home }”点游戏的名字。
beside-made-open = 在 Modivi 里打开 { $to }
beside-made-stay = 留在 { $from }
beside-remove-theirs = 实例会从 { $launcher } 里消失：它的模组、设置和世界会移到 Modivi 的备份里。什么都不会删除，可以在“{ history-title }”里找回。
beside-played = 这些世界在那边已经玩过
    .about = 它们会和文件夹一起移走。{ $from } 里留下原来的世界，没有在新游戏里建的东西。
