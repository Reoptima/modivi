# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names }和{ $last }
wait-sentences = { $first }{ $then }
wait-looked = { $days ->
        [0] 今天 { $time } 查过。
        [1] 昨天 { $time } 查过。
       *[other] { $when }查过。
    }
wait-count = { $all } 个模组里有 { $n } 个准备好了。

wait-page = 等模组更新
    .about = 勾选没有它就不换版本的模组，“{ main-nav-home }”会显示其中哪些已经有了 { $version } 的版本。
    .go = 等 { $version }……
wait-page-next = 等下一个版本
    .about = Minecraft 出新版本后，“{ main-nav-home }”会显示哪些模组已经准备好。
    .go = 等下一个
wait-page-waiting = 正在等 { $n } 个模组
wait-page-names = { $names }。
wait-who = 选择模组……
wait-stop = 不再等

wait-choose = 等 Minecraft { $version }
    .about = 勾选没有它就不换版本的模组。等勾选的模组都有了 { $version } 的版本，“{ main-nav-home }”会出现切换按钮。
    .ok = 等
wait-choose-ready = { $all } 个模组里有 { $n } 个已经准备好
wait-choose-list = 还没准备好
wait-choose-risk = 没有它，{ $place }里的东西会消失
wait-choose-held = 它自己已经出了，但它需要的{ $kind ->
        [library] 前置库
       *[mod] 模组
    } { $needs } 还没出
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = 它自己已经出了，但还不能和 { $needs } 一起用
wait-choose-stale = 一年多没更新了，可能不会再出
wait-choose-updated = { $ago }更新
wait-choose-not-yet = 还没有对应版本
wait-choose-libraries = 不用勾选前置库：模组需要的前置库也出了，才算准备好。
wait-choose-unknown = { $n ->
        [1] { $names } 不在 Modrinth 上，我查不到它的消息。请去作者的页面看看。
       *[other] { $names } 不在 Modrinth 上，我查不到它们的消息。请去作者的页面看看。
    }
wait-choose-net = 等待期间，Modivi 每天向 Modrinth 和 { $loader } 查询一次有什么更新。

wait-home = 正在等 Minecraft { $version }
wait-home-next = 正在等 Minecraft 的下一个版本
    .text = 现在最新的是 { $version }，你用的就是它。下一个版本出来后，我会显示哪些模组已经准备好。
wait-home-ready = 你等的模组都有了 Minecraft { $version } 的版本
wait-home-off = { $n ->
        [1] { $names } 还没出：切换时会关闭它。
       *[other] { $names } 还没出：切换时会关闭它们。
    }
wait-home-asking = 正在查看已经出了什么……
wait-home-silent = 暂时没能查到已经出了什么，稍后会再试。
wait-home-loader = { $loader } 还没有对应的版本，没有它模组就不能运行。
wait-home-newer = { $version } 已经出了，模组可能会直接支持它。
wait-home-held = 只差 { $name }：它自己已经出了，但{ $kind ->
        [library] 它的前置库
       *[mod] 它需要的模组
    } { $needs } 还没出。
# The same, but there it does not run beside another one, $needs.
wait-home-clash = 只差 { $name }：它自己已经出了，但还不能和 { $needs } 一起用。
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = 新版本都出了，只剩检查文件本身。
wait-home-part = { $n ->
        [1] { $came } 已经出了。
       *[other] { $came } 已经出了。
    }还在等 { $rest }。
wait-home-names = 还在等 { $names }。
wait-home-old = { $site ->
        [none] 这是{ $ago }的情况：之后一直没有网络连接。
       *[other] 这是{ $ago }的情况：之后 { $site } 一直没有回应。
    }
wait-newer = 等 { $version }
wait-how = 怎么切换
wait-absent = 还在等 { $n } 个适用于 { $version } 的模组
    .about = { $names }。出来后可以从这里安装。
wait-put = 已有 { $version } 版本：{ $names }
    .ok = 安装
wait-missing = 装这个游戏的时候，这些模组还没有适用于 { $version } 的版本。出来后，“{ main-nav-home }”里会出现“{ wait-put.ok }”按钮。
wait-missing-out = { $name }：已经出来了
