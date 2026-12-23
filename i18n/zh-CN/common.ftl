common-quote = “{ $text }”

common-list-sep = {"、"}

common-close = 关闭

common-cancel = 取消

common-back = 返回

common-stop = 停止
common-pause = 暂停

common-beta = 测试版
    .text = 这个部分是新的：可以使用，但还在改进中，可能会有错误。

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = 排序
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = 详情

common-memory-unknown = 没能知道电脑有多少内存。
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] “安装客户端”（“Install client”）
       *[other] “Install client”
    }
common-install-server = { $loader ->
        [NeoForge] “安装服务器”（“Install server”）
       *[other] “Install server”
    }

common-group-off = 你有，但是关着——启用

common-close-game-first = 请先关闭游戏：游戏关闭时会自己重写设置。
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = 和电脑一样
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }：{ $choice }
common-ver-update = 从 { $from } 到 { $to }

common-bulk-all = 全选

common-bulk-picked = 已选：{ $n }

common-bulk-clear = 取消选择

# Undo or delete a backup that is no longer there.
common-backup-missing = 此备份不可用。它可能已被删除，或者更改已撤销。

# Gallery and mod screenshots.
common-picture = 第 { $n } 张图片，共 { $total } 张

# Shared action on two pages.
common-delete-forever = 永久删除

# Shared action on two pages.
common-check-again = 再查一次
