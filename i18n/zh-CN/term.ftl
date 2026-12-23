# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = 客户端就是玩家电脑上的 Minecraft 游戏，玩家用它进入服务器。在这里指你在 Modivi 里的游戏。
term-client-pack = 客户端整合包是玩家为了进入服务器而安装的模组：服务器需要的全部模组，再加上方便玩家的仅客户端模组。在这里指你游戏里的模组。
term-client-mod = 仅客户端模组只在玩家的游戏里运行，比如界面、小地图、光影、加速。服务器用不着它：有些模组加载器会在服务器上跳过它，而在另一些加载器上，它可能让服务器启动不了。
term-server-mod = 仅服务端模组只在服务器上运行，比如备份、玩家权限、建筑保护。玩家不需要安装它。
term-side = 模组的运行环境，就是它在哪里运行：客户端、服务端，或者两边都要。这是模组作者在 Modrinth 上或模组文件里写明的。
term-loader = 模组加载器是运行模组的程序：Fabric、Quilt、Forge 或 NeoForge。给一种加载器做的模组在另一种里用不了，所以服务器和客户端必须用同一种。
term-eula = EULA 是 Mojang 的 Minecraft 最终用户许可协议，是所有运行游戏和服务器的人都要遵守的规则。没接受之前，服务器不会启动。
term-address = 服务器在这台电脑上的地址。127.0.0.1 就是这台电脑自己，冒号后面的数字是端口，玩家通过这个端口进入服务器。Minecraft 常用的端口是 25565。
term-properties = server.properties 是服务端配置文件，也就是服务器最主要的设置文件，里面有游戏模式、难度、最多能进多少玩家和端口。服务器第一次启动时会生成这个文件。
term-java = Java 是让 Minecraft 在电脑上运行的程序。新版本的游戏需要新版本的 Java；Minecraft 启动器会自己装好需要的那个。
term-ram = 内存（RAM）是电脑里让正在运行的程序工作的地方。内存不够时，程序会变卡或者被关掉。
term-game-memory = 游戏内存就是电脑内存里允许游戏占用的那部分，在启动器里设置。太少游戏会卡顿、崩溃，太多整台电脑都会变慢。
term-jvm-args = JVM 参数是 Minecraft 启动器某个安装里的一行 Java 设置。其中 -Xmx 后面的数字就是游戏最多能用多少内存：-Xmx6G 就是 6 GB。
term-port = 端口是电脑上“入口”的编号，游戏通过它连接服务器。它写在地址里冒号的后面。Minecraft 常用的端口是 25565。
term-chunk = 区块是世界里 16 × 16 格方块的一块。游戏按区块来生成、保存和显示世界，渲染距离也是用区块来算的。
term-datapack = 数据包是给世界用的一组数据：配方、建筑、新规则等。它通常放在世界文件夹里，只在那个世界里生效。
term-no-spawn = 有火把等方块光的地方、玻璃、树叶、冰、下半砖、土径或耕地上、高度不足两格的地方、水中和铁轨上、离世界出生点 24 格以内、「蘑菇岛」和「深暗之域」生物群系里，都不会生成怪物。离玩家 24 格以内也不会生成。蜘蛛只要一格高度但需要更宽的地方，末影人需要三格：这一层不标出它们的位置。史莱姆和溺尸有自己的规则。
term-portal-search = 游戏寻找传送门的范围：另一侧以所需的点为中心的正方形，下界每个方向 16 格，主世界 128 格，任何高度。游戏会选其中最近的传送门；如果一个都没有，就在这个点旁边新建一个。
term-portal-one-way = 单向传送门会通往另一个传送门，但从那里回来时却不会回到它，而是到第三个传送门。游戏不会记住成对关系：每次穿过时，它都会重新寻找另一侧最近的传送门。
term-fresh = 刚发布的版本更容易出错：试过的人还不多。作者通常很快就会修好，所以最好等一两天。
