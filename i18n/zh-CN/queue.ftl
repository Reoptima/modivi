queue-more = 详细
queue-go-on = 继续
    .tip = 把没做完的做完，开始了的下载从停下的地方接着下。
queue-pause-tip = 停下工作：已下载的会保留，随时可以继续——从停下的地方接着下。
queue-line-reading = 正在检查游戏……
queue-line-pack = 正在查看整合包里有什么……
queue-line-getting = 正在下载 { $first } · { $mb }
queue-line-getting-two = 正在下载 { $first } 和 { $second } · { $mb }
queue-line-getting-more = 正在下载 { $first } 和另外 { $n } 个 · { $mb }
queue-line-mb = { $got } / { $size }
queue-line-parts = 分块
    .tip = 已开启“{ setup-parts }”：这里的下载会卡住，所以文件分成小块下载。慢一些，但能下完。可以在“{ setup-title }”里关闭。
queue-line-doing = { $task }……
queue-line-checking = 正在检查结果……
queue-line-pausing = 正在暂停……
queue-line-paused = 已暂停：{ $task }
queue-line-paused-mb = 已暂停：{ $task } · { $mb }
queue-line-game = 关掉游戏后我就接着做：{ $task }
queue-line-launcher = 关掉 Minecraft 启动器后我就接着做：{ $task }
queue-line-offline = 网络断了。恢复后我会自己接着下载
queue-line-more = 队列中还有 { $n } 项
queue-line-play = 然后我会打开游戏
queue-line-done = 已完成：{ $task }
queue-line-failed = 没成功：{ $n } / { $total }
queue-line-decide = { $n ->
    [1] 有一项任务等你决定
   *[other] 等你决定的任务：{ $n } 项
}
queue-title = 进度
queue-decide = 需要你决定
queue-now = 当前：{ $task }
queue-now-paused = 已暂停：{ $task }
queue-cancel-rest = 取消剩下的
    .tip = 已经装上的会保留，其余的不再做。可以在“{ history-title }”里恢复。
queue-next = 接下来
queue-done = 已完成
queue-remove = 移出队列
queue-button-named = { $button }：“{ $task }”
queue-parts = 分块下载
queue-pace-finding = 正在为这个网络找合适的分块大小。
queue-pace-small = 这个网络会打断较长的下载，所以文件分成小块下载。会慢一些，但能下完。
queue-pace-few = 同时下载很多块时这个网络会变慢，所以同时下载的块少一些。会慢一些，但能下完。
queue-pace-usual = 网络一切正常：分块很大，速度和平常一样。
queue-undo = 恢复
queue-space = 磁盘空间
queue-stopped = 已停止
queue-stopped-left = 已停止，还剩 { $n } 项改动
queue-in-game = 在“{ $game }”
queue-files-wait = 还有 { $n } 个文件在等待
queue-steps = 已完成 { $done } / { $total }
queue-old-stay = 新版本下载好之前，旧版本会留着：游戏照常运行。
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = 仍要放入
    .tip = 即使有这个问题，也放入新文件。之后都可以还原。
queue-hint = 可以继续安装：新的会排进队列。所有改动都能在“{ history-title }”里恢复。
queue-paused-hint = 暂停不会丢东西：已下载的会留着，“{ queue-go-on }”会从停下的地方接着下。这期间可以玩游戏：旧版本都还在。
queue-in-queue = 排队中
queue-getting-pct = 正在下载，{ $pct }%
queue-went = 完成
queue-not-got = 没成功
queue-close = 还没全部装好
queue-close-state = 已完成 { $done } / { $total }{ $more ->
    [0] 。
   *[other] ，队列中还有 { $more } 项。
}
queue-close-note = 现在关闭的话，做好的部分会保留。下次打开 Modivi 时会提议装完剩下的。
queue-close-beside = 新游戏还没有复制完。现在关闭的话，它不会出现：以后需要再次把它装在旁边。原来的游戏不会变。
queue-close-new = 启动器里还没有新配置。现在关闭的话，它不会出现：需要重新安装整合包。
queue-close-wait = 等一下
queue-close-now = 现在关闭
queue-left = 上次没有全部装上
queue-left-note = 还剩 { $n } 项更改。现在可以接着装完。
queue-left-go = 装完剩下的
queue-left-no = 不用了
queue-left-unmade = 配置“{ $name }”还没有做好：上次 Modivi 在做好之前就被关闭了。
queue-left-make = 安装
queue-task-in = { $task }（用于“{ $game }”）
queue-line-in = { $what }（用于“{ $game }”）
queue-line-stopped = 已停止：{ $task }
queue-line-server = 停止服务器后我就接着做：{ $task }

queue-journal-error = 已应用更改，但未能正常保存日志。请在“{ history-title }”里检查副本。

queue-line-copying = 正在复制世界“{ $world }” · { $mb }
queue-line-copying-first = { $task }：正在复制“{ $world }” · { $mb }
queue-line-putting = 正在恢复世界“{ $world }” · { $mb }
queue-copies-first = 等所有副本都做好并检查过，才会开始改加载器和模组。
queue-pause-copies = 做好的副本会保留，没做完的以后从头开始。
queue-copies-beside = 原来的游戏不会变：只从里面取副本。
queue-pause-beside = 已复制的内容不会保留：以后会从头开始复制。
