crash-what-block = 方块

crash-what-mob = 生物

crash-what-item = 物品

crash-what-picture = 图片

crash-when = { $month }月{ $day }日 { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = 电脑的[内存](term-ram)不够了，[Java](term-java) 只好停下来。玩游戏前，请关掉浏览器和其他占内存的程序。

crash-pc-memory-too-much = 电脑的[内存](term-ram)不够了，[Java](term-java) 只好停下来。玩游戏前，请关掉浏览器和其他占内存的程序。另外，分给游戏的内存太多了：电脑一共 { $pc } GB，给了游戏 { $now } GB。最好只给它 { $give } GB。

crash-memory-give = 游戏的[内存](term-game-memory)不够了：它最多可以用 { $now } GB。给它 { $give } GB 吧——电脑一共 { $pc } GB，其他程序也够用。

crash-memory-max = 游戏的[内存](term-game-memory)不够了，但已经不能再多给了：电脑一共只有 { $pc } GB，游戏现在最多可以用 { $now } GB。可以试试把游戏设置里的渲染距离调小，或者少装几个模组。

crash-memory-launcher = 游戏的[内存](term-game-memory)不够了。请多给它一些：在 Minecraft 启动器里打开“安装”，选中你的版本，点“更多选项”，在“[JVM 参数](term-jvm-args)”里把 -Xmx 后面的数字调大（-Xmx6G 就是 6 GB）。

crash-memory-launcher-had = 游戏的[内存](term-game-memory)不够了（最多有 { $mb } MB）。请多给它一些：在 Minecraft 启动器里打开“安装”，选中你的版本，点“更多选项”，在“[JVM 参数](term-jvm-args)”里把 -Xmx 后面的数字调大（-Xmx6G 就是 6 GB）。

crash-memory-other = 游戏的[内存](term-game-memory)不够了。请多给它一些：在 { $launcher } 里打开这个实例的设置，把内存调大。

crash-memory-other-had = 游戏的[内存](term-game-memory)不够了（最多有 { $mb } MB）。请多给它一些：在 { $launcher } 里打开这个实例的设置，把内存调大。

crash-java-mod = “{ $name }”是为更新版本的 Minecraft 做的：它需要 [Java](term-java) { $need }，而游戏用的是 Java { $have }。请装上适合你游戏版本的那一版。

crash-java-some = 有个模组是为更新版本的 Minecraft 做的：它需要 [Java](term-java) { $need }，而游戏用的是 Java { $have }。请装上适合你游戏版本的模组。

crash-java-newer = 有个模组是为比你更新的 Minecraft 版本做的。请装上适合你游戏版本的模组。

crash-missing-in-game = { $who ->
        [named] “{ $name }”
       *[some] 有个模组
    }在游戏本体里找一样东西，却没找到：它是为另一个 Minecraft 版本做的。请装上适合你游戏版本的那一版。

crash-missing-in-mod = { $who ->
        [named] “{ $name }”
       *[some] 有个模组
    }在“{ $owner }”里找一样东西，却没找到：它们的版本互相不配。请把两个都更新——如果最近更新过“{ $owner }”，也可以换回以前的版本。

crash-missing-mod = { $who ->
        [named] “{ $name }”
       *[some] 有个模组
    }在找另一个模组的一部分（{ $part }），却没找到。多半是还需要再装一个模组：模组页面上写着它需要什么。

crash-mixin = “{ $name }”没能把自己的代码放进游戏里。模组是为另一个 Minecraft 版本做的，或者和别的模组冲突时，就会这样。请更新它，或者把它关掉。

crash-loading = 模组“{ $name }”没有加载成功，游戏停止了。模组是为另一个 Minecraft 版本做的，或者本身有错误时，就会这样。请更新它，或者把它关掉。

crash-disk-full = 磁盘满了，游戏没法写入文件。请腾出一些空间：在“{ space-title }”里可以看到什么占得最多。

crash-gpu = 游戏用的是较弱的显卡“{ $used }”，可电脑里有更强的——“{ $better }”。{ $os ->
    [windows] 请让 Minecraft 用它：在 Windows 的图形设置里点“{ $browse }”，{ $java ->
            [found] 选择游戏的 Java（路径可以用按钮复制）
           *[unknown] 选择启动游戏用的 javaw.exe
        }，然后设成“{ $high }”。
    [macos] 要让游戏用更强的那块，请在 macOS 的电池设置里关掉自动切换显卡。
   *[other] 用更强的显卡启动游戏：很多启动器有这个设置；没有的话，环境变量 DRI_PRIME=1 会有帮助（NVIDIA 显卡用 prime-run 命令）。
}
crash-browse = 浏览
crash-high-performance = 高性能

crash-driver = 是显卡驱动出错了，不是游戏本身的问题。最有效的办法通常是从显卡厂商的网站装一个最新的驱动。

crash-driver-vendor = 是显卡驱动出错了，不是游戏本身的问题。最有效的办法通常是从 { $vendor } 的网站装一个最新的驱动。

crash-maximum = { $rule } 或更早版本
crash-fabric-missing = 当时缺少 { $owner } 所需的 { $target }。
crash-fabric-conflict = { $owner } 与 { $target } 不兼容。当时安装的是 { $found }。
crash-fabric-version = { $owner } 需要 { $target }，当时安装的是 { $found }。
crash-fabric-unknown = { $name } — 未确认启用的版本
crash-fabric-now = 当前游戏 · { $list }
crash-startup = 模组加载器不肯启动游戏：有些模组缺少，或者互相不配。去“我的游戏”页面看看——那里多半已经有能修好它的按钮了。

crash-shaders-not-it = 不是光影的错：不管开不开光影，游戏都崩溃过。

crash-shaders-on = 崩溃的时候开着光影 { $names }。

crash-shaders-try = 崩溃的时候开着光影 { $names }。试试换一个光影，或者不开光影玩——如果不再崩溃，就是它们的问题。

crash-suspect-gone = “{ $name }”后来已经被移除了。如果不再崩溃，就说明问题出在它身上。

crash-suspect-updated = “{ $name }”后来更新过了（以前是 { $then }，现在是 { $now }）——错误也许已经修好了。

crash-suspect-off = 关闭“{ $name }”，在游戏中重复相同操作。然后重新启用该模组并比较结果。

crash-suspect-several = 从报告里看不出是这些模组中哪一个的错。请逐个检查，先从“{ $name }”开始：把它关掉，在游戏中重复相同操作，再重新打开。如果关掉某个模组后不再崩溃，问题很可能就出在它身上。

crash-no-suspect = 从报告里看不出是哪个模组的错。如果还崩溃，就打开报告，给帮你装模组的人或者模组作者看。

crash-only-engine = 错误里只出现了几乎所有操作都会经过的模组——它们自己很少出错。如果还崩溃，请把报告给其中某个模组的作者看。

crash-pack = 还可以暂时关掉资源包“{ $name }”：它改动了游戏崩溃时正在处理的东西。
