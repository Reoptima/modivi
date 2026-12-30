mcp-title = AI 应用
mcp-about = 这台电脑上的 Claude、ChatGPT 或其他 AI 可以通过 Modivi 处理你的模组。Modivi 自己不带 AI。
mcp-tools = 允许 AI 向 Modivi 提问
    .hint = 它会看到模组、问题、崩溃、设置和世界的名字。
mcp-deeds = 可以改动游戏
    .hint = 安装、更新和关闭模组，修改设置。会先给你看计划。
mcp-alone = 直接执行，不用按“{ mcp-plan-yes }”按钮
    .hint = 由 AI 自己决定。可以在“{ history-title }”里恢复。
mcp-private = Modivi 的回答会发给你连接的 AI。
    .hint = Modivi 会从回答里去掉你的系统用户名、游戏昵称、文件夹、服务器地址和聊天内容。
mcp-past = 这些勾选只管 AI 通过 Modivi 做的事。
    .hint = 如果它自己能访问电脑上的文件，也可以不经过 Modivi 改动游戏。这样的改动 Modivi 无法撤销。
mcp-connect-open = 连接…
mcp-history = AI 改过什么
mcp-moved = Modivi 现在换了位置，AI 找不到它了。请重新连接。
mcp-connect = 连接 AI
mcp-connect-needs = 需要这台电脑上的应用：在浏览器或手机上不行。
mcp-connect-place = AI 会从 Modivi 现在的位置启动它，而这个文件夹可能会被清理。请先把 Modivi 移到固定位置。
mcp-connect-drag = Modivi 现在是从临时位置打开的，之后 AI 在那里会找不到它。请把 Modivi 拖到“应用程序”文件夹，再从那里打开。
mcp-claude = Claude
mcp-claude-about = Claude 会打开 Modivi 的页面，请在那里点“Install”。凡是从文件安装的扩展，它都会显示红色警告。
mcp-claude-connect = 连接到 Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT 会打开 Modivi 的页面，请在那里点“连接”。Codex 会一起连接。
mcp-chatgpt-again = 如果 ChatGPT 里已经有 Modivi，请先把它删除，再连接：否则 ChatGPT 会继续从原来的位置启动 Modivi。
mcp-chatgpt-connect = 连接到 ChatGPT
mcp-connect-shown = Modivi 的页面已在 { $app } 中打开。
mcp-connect-none = 在这台电脑上没有找到 { $app } 应用。
mcp-connect-failed = 没能在 { $app } 中打开 Modivi 的页面。
mcp-other = 其他应用
mcp-other-about = 任何能通过 MCP 连接程序的应用：LM Studio、Claude Code。
mcp-other-copy = 复制配置
mcp-other-copied = 已复制。把它粘贴到那个应用的设置里。
mcp-connect-then = 然后用平常的话告诉 AI，例如：“用 Modivi 看看游戏为什么崩溃，然后修好它”。
mcp-connect-age = 每个 AI 都有自己的年龄规定
mcp-page = 你的 Minecraft: Java Edition：模组、崩溃和设置。只有在 Modivi 里允许后才会改动。
mcp-page-short = 你的 Minecraft: Java Edition 的模组、崩溃和设置
mcp-alone-ask = 让 AI 自己决定吗？
mcp-alone-does = 它会直接安装、更新和关闭模组并修改设置，不再询问。模组只来自 Modrinth，旧文件会留在副本里。
mcp-alone-risk = AI 可能会出错，也可能相信别人写的模组介绍。它不能永久删除东西，也不能改动世界；新出的、不太有人知道的模组仍然要等你按按钮。
mcp-alone-yes = 允许
mcp-plan = AI 建议 { $n } 项改动
mcp-plan-reads = AI 建议了一些改动
mcp-plan-reading = 正在检查结果会怎样…
mcp-plan-back = AI 想恢复原样
mcp-plan-from = { $app } · { $ago } · 游戏 { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = AI
mcp-plan-words = 这是它说的话，Modivi 没有核实：
mcp-plan-changed = 游戏文件在此期间有变化，所以重新计算了计划。请再看一遍。
mcp-plan-yes = 应用
mcp-plan-no = 拒绝
mcp-do = { $act ->
        [update] 更新 { $name }
        [older] 把 { $name } 换回之前的版本
        [add] 安装 { $name }
        [on] 启用 { $name }
        [off] 关闭 { $name }
        [remove] 移除 { $name }
       *[copy] 复制世界“{ $name }”
    }
mcp-do-settings = 模组“{ $name }”的设置
mcp-do-options = 游戏设置
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }：{ $from } → { $to }
mcp-how-modrinth = { $versions } · 来自 Modrinth
mcp-how-worlds = { $place }里有它的方块或物品，{ $lost ->
        [off] 没有这个模组它们就会消失
       *[older] 换成旧版本后其中一部分会消失
    }。{ $copy ->
        [made] { $n ->
            [1] Modivi 会先复制这个世界。
           *[other] Modivi 会先复制这些世界。
        }
       *[there] { $n ->
            [1] 这个世界已经有副本了。
           *[other] 这些世界已经有副本了。
        }
    }
mcp-wait-copy = 无法复制世界“{ $world }”：{ $why }
mcp-wait-room = 世界副本还缺 { $lack } 的空间。
mcp-wait-unread = 无法读取“{ $name }” { $version } 的文件，所以不知道它是否适合其他模组。
mcp-wait-new = “{ $name }”是一个新的、不太有人知道的模组：下载 { $loads } 次，在 Modrinth 上 { $days } 天。
mcp-task = AI 的计划：{ $n } 项改动
mcp-task-back = 恢复 AI 改过的内容
mcp-failed = AI 的计划没有成功，什么都没有改
mcp-failed-back = 没能恢复 AI 的改动
mcp-did = AI 做了 { $n } 项改动
mcp-did-words = { $ago } · 它说：“{ $why }”
mcp-did-copied = { $n ->
        [1] 已复制的世界：{ $names }
       *[other] 已复制的世界：{ $names }
    }
mcp-did-fine = 之后 Modivi 检查了游戏：没有问题。
mcp-did-seen = 知道了
mcp-did-undo = 恢复原样
mcp-did-more = 还有 { $n } 项
