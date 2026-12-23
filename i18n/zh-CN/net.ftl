net-link-report = 报告问题

net-link-wiki = 百科

net-link-donate = 支持作者

net-gb = { $gb } GB

net-gb-tenths = { $whole }.{ $tenth } GB

net-installed = 已安装：{ $files }

net-dep-failed = {" "}（没能装上它需要的内容——{ $error }）
net-from-fabric = { $name }（来自 Fabric 官网）

net-already = 已经装好了

net-installed-unchecked = 已安装：{ $name }。杀毒软件没有回应，所以没能检查这个文件。

net-backed-up = 已放进备份：{ $name }

net-updated = 已更新：{ $name }（版本 { $version }）

net-disabled = 已关闭：{ $name }
net-enabled = 已启用：{ $name }

net-restored = 已恢复原样：{ $n } 个文件

net-wrote = 已写入设置：{ $file }

net-loader-updated = { $loader } 已更新到 { $version }

net-launcher-switched = 启动器已切换到 Minecraft { $mc }（{ $loader } { $version }）

net-memory-set = 现在游戏最多可以用 { $gb } GB 内存

net-failed = 出错了

net-loader-no-profile = { $loader } 没有发来版本说明

net-loader-by-hand = { $loader } 只能用它自己的安装程序安装，安装程序在 { $loader } 官网上
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = 没能把 { $loader } 装进这个版本：它的文件结构和安装程序生成的不一样，不清楚哪些内容可以改。文件没有任何改动。用 { $loader } 官网的安装程序可以在旁边加一个普通版本。

net-no-launcher-profile = 启动器里没有 { $version } 版本的配置

net-no-version = Modrinth 上没有适合 { $loader } { $mc } 的版本

net-no-version-plain = Modrinth 上没有适用于 { $mc }（不装模组加载器）的版本

net-no-version-any = Modrinth 上没有适用于 { $mc } 的版本

net-no-files = 这个版本没有文件

net-odd-path = 路径很奇怪

net-suspicious-link = 链接可疑：{ $url }

net-odd-name = 文件名很奇怪：{ $file }

net-danger = 杀毒软件在“{ $file }”里发现了危险内容，所以没有安装这个模组

net-github-wait = GitHub 请你等一分钟：连续搜索太多次了

net-read-enough = 已经读够了

net-no-ranges = 服务器不支持分段下载文件

net-before-start = 位置在文件开头之前

net-no-size = 不知道大小

net-unreadable = 没能读取

net-file-failed = { $name }：{ $why }
net-why-offline = 网络断了。点“重试”会从断开的地方接着下载。
net-why-broke = 连接断了三次。点“重试”会从断开的地方接着下载。
net-why-broke-parts = 连接断了三次。点“{ queue-parts }”会从断开的地方接着下载。
net-why-down = { $site } 现在没有响应。过几分钟再试试。
net-why-closed = { $site } 不允许从这个网络访问。
net-why-gone = { $site } 上已经没有这个文件了。
net-why-spoilt = 文件两次下载下来都是坏的。
net-why-full = 磁盘空间不够。
net-why-denied = 没有写入游戏文件夹的权限。
net-why-locked = 文件被另一个程序占用——多半是游戏或启动器。
net-why-stopped = 已停止。
net-say-net = 连不上 { $site }。请检查网络。
net-say-down = { $site } 现在没有响应。过几分钟再试试。
net-say-closed = { $site } 不允许从这个网络访问。
net-say-busy = { $site } 让你等一分钟：连续请求太多了。
net-say-old = { $site } 不再回应这个版本的 Modivi。请更新 Modivi。
net-say-clock = 无法确认这就是 { $site }：电脑的时钟好像不对。它显示今天是 { $year }-{ $month }-{ $day }。请检查日期和时间。
net-say-swapped = Modivi 和 { $site } 之间有东西在替换连接：多半是杀毒软件，或者学校、公司的网络。请换一个网络试试。
net-say-gone = { $site } 上没有这个：可能已经被删了。
net-say-odd = { $site } 返回了看不懂的内容。稍后再试试。

net-install-made = Minecraft 启动器里有了新配置“{ $name }”
net-install-there = 配置“{ $name }”已经在 Minecraft 启动器里了
net-install-removed = 已移走配置“{ $name }”：它的文件夹在 Modivi 的备份里
net-install-gone = Minecraft 启动器里没有配置“{ $name }”
net-install-open = 请先关掉配置“{ $name }”里的游戏
net-install-made-in = { $launcher } 里有了新配置“{ $name }”
net-install-folder = 文件夹“{ $path }”已被占用：请给配置换个名字
net-install-unsafe = Modivi 不会整个移走文件夹“{ $path }”：它不是单个游戏的文件夹。请在 Minecraft 启动器里移走配置，文件夹请自己整理

net-settings-stale = “{ $file }”中的设置已更改。我保留了当前设置。请重新打开设置。

# Old queued settings write without the original fingerprint.
net-settings-legacy = 旧任务没有原始版本。请重新打开设置并再次修改。
