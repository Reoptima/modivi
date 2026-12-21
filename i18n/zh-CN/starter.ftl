# Texts of src/starter.rs. The notes are in the Russian file.

starter-play = 开始游戏
starter-latest-release = 最新版本
starter-latest-snapshot = 最新快照

starter-start = 开始玩模组
    .text = 回答几个问题，Modivi 就会装好模组加载器并挑选模组。启动器里会出现一个带模组的新配置。
    .button = { quiz-title }
    .tip = Fabric 和提速模组已经勾好了：可以直接点“下一步”和“安装”。安装前我还会再问一次。
# What a first start with mods gives: three short lines with a tick, under the card.
starter-gain-fast = 帧数更高，游戏更流畅
starter-gain-safe = 其他配置和世界保持原样
starter-gain-undo = 一切都可以撤销
starter-not-ready = 还没有适合 { $loader } 的游戏版本

starter-first = 请先打开 Minecraft 启动器
    .text = 看起来这台电脑上还从没打开过 Minecraft 启动器。请打开它，登录你的账号，然后关掉。之后 Modivi 就能安装模组了。
    .open = 打开启动器
    .get = 如果没有启动器，请从 minecraft.net 或 Microsoft Store 安装。

starter-set = 还没有模组
    .text = Modivi 会为 { $loader } 挑选模组：提速、好看、方便以及和朋友一起玩的，要装哪些由你勾选。
    .button = { quiz-title }
    .find = 找其他模组

starter-added = 启动器里现在有配置“{ $install }”，带 { $loader } { $version }

starter-wrong-plain = 启动器会启动没有模组的游戏：它选中的是配置“{ $now }”，但 Modivi 检查的是“{ $want }”。
starter-wrong-other = 启动器会启动另一个配置：它选中的是“{ $now }”，但 Modivi 检查的是“{ $want }”。
starter-wrong-plain-none = 启动器会启动没有模组的游戏：它选中的是配置“{ $now }”，而且没有 { $game } 的配置。
starter-wrong-other-none = 启动器会启动另一个配置：它选中的是“{ $now }”，而且没有 { $game } 的配置。
starter-wrong-pick = 选择“{ $want }”
starter-wrong-add = 添加到启动器
starter-wrong-by-hand = 关掉启动器，Modivi 就会自己选中它。也可以自己选：在启动器里点“{ starter-play }”按钮左边的配置名称，选“{ $want }”，再点“{ starter-play }”。启动器会记住这个选择。
starter-wrong-close = 关掉 Minecraft 启动器，Modivi 就会自己添加配置。
starter-picked = 启动器里已选中配置“{ $name }”
starter-pick-open = Minecraft 启动器开着：请关掉它再点一次
