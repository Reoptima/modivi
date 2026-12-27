answers-fix = 排查问题
answers-install = 安装和配置模组
answers-files = 世界、文件和画面
answers-more = 联机与操作
answers-empty = 没有匹配项。请试试“崩溃”“撤销”或“按键”等关键词。
answers-blocked = 请先关闭帮助，完成当前编辑，再切换页面。
answers-walk = 认识 Modivi
answers-noqueue = 队列为空。下次安装时会显示进度。
answers-results = 相关问题
answers-tip = 注意事项
answers-glossary = 词汇表中的匹配项
answers-back = 返回列表
answers-stop = 怎么 如何 为什么 游戏 模组 我的

answers-crash = 为什么游戏启动不了？
    .words = { main-nav-crashes } 无法启动 打不开 闪退 崩溃 报错 启动失败 minecraft
    .answer = 先在“{ main-nav-home }”查看启动错误。如果游戏已关闭，请查看最近的崩溃记录。
    .steps = 点击“{ main-refresh }”，对照模组要求检查游戏版本和加载器。
        打开“{ main-nav-crashes }”，对照出错时间和最近的改动。若刚更新过，请查看“{ history-title }”。
    .note = Modivi 在本机分析报告和日志。有些故障没有记录，请核对所选的游戏配置。从主页隐藏提醒会保留报告。
    .open = { tour-open } · { main-nav-crashes }

answers-undo = 如何恢复旧版模组？
    .words = { history-title } 回退 回滚 撤销 更新 还原 备份 历史 上一版本
    .answer = 如果还有备份，就能还原这次改动涉及的所有文件。
    .steps = 关闭游戏，在“{ history-title }”打开更新记录，核对版本和文件。
        点击记录旁的“{ history-undo }”箭头并确认。还原操作也会记入历史。
    .note = 先撤销对这些文件的后续改动，避免出现两个版本。没有备份时，请在模组页面查看“{ pages-other-versions }”。
    .open = { tour-open } · { history-title }

answers-library = 为什么还要装另一个模组？
    .words = { main-nav-build } 前置 依赖 库 缺少 需要 fabric api
    .answer = 有些模组依赖共用代码库。库本身可能没有可见效果。
    .steps = 在“{ main-nav-build }”打开模组，核对“{ page-fact-requires }”和建议下载的文件。
        在“{ pages-tab-libraries }”打开库，查看“{ page-fact-needed-by }”了解哪些模组需要它。
    .note = 缺少库时，在“{ main-nav-home }”查找适合游戏版本和加载器的解决方法。
    .open = { tour-open } · { main-nav-build }

answers-queue = 下载中断后怎么继续？
    .words = { queue-title } 队列 暂停 卡住 下载失败 重试 网络
    .answer = 进度栏会显示队列是否在等待联网或游戏关闭。
    .steps = 点击“{ queue-more }”，根据提示关闭游戏或重新连接网络。
        若已暂停，点击“{ queue-go-on }”。若任务失败并有重试按钮，请点击重试。
    .note = 只会重试失败的操作。已安装的文件会保留。
    .open = { tour-open } · { queue-title }

answers-speed = 如何提高帧率？
    .words = { speed-title } 卡顿 掉帧 慢 性能 优化 fps 内存 运存 RAM
    .answer = 缩短渲染距离能减少电脑需要绘制的地形。
    .steps = 在“{ main-nav-more }”打开“{ speed-title }”，查看“{ speed-distance }”下的建议。
        采用建议值，或点击兼容模组旁的“{ speed-install }”。重启后比较帧率。
    .note = 如果没有距离设置，先启动一次游戏再退出。可在“{ history-title }”撤销改动。
    .open = { tour-open } · { speed-title }

answers-issues = 别人遇到过这次崩溃吗？
    .words = { main-nav-crashes } github 作者 已知问题 错误报告 类似 bug
    .answer = 对于符合条件的崩溃，Modivi 会在 GitHub 搜索类似报告。如果加载器拒绝启动，只分析本地日志。
    .steps = 打开“{ main-nav-crashes }”。当前问题会自动搜索。旧记录中若有“{ pages-authors-search }”，可点击搜索。
        打开搜索结果，对照错误信息和模组版本。相似的报告不能证明原因相同。
    .note = GitHub 只会收到错误关键词和方法名，不会收到完整日志。如果没有结果，请检查最近的改动。
    .open = { tour-open } · { main-nav-crashes }

answers-game = 如何切换 Minecraft 配置？
    .words = { games-title } 实例 配置文件 文件夹 启动器 prism modrinth 模组不见了
    .answer = 所选配置决定显示哪些模组、世界和备份。
    .steps = 有多个配置时，点击“{ main-play }”上方的游戏名称，核对启动器和版本。
        点击目标配置旁的“{ games-show }”，再检查“{ main-nav-build }”。
    .note = 若没有该配置，请先在启动器中创建，再点击“{ games-again }”。
    .open = { tour-open } · { games-title }

answers-quiz = 新手该选哪些模组？
    .words = { quiz-title } 入门 推荐 第一次 加载器 fabric forge
    .answer = Modivi 会根据游戏版本和你的需求推荐模组。
    .steps = 打开“{ quiz-title }”。如果需要，选择加载器并点击“{ quiz-next }”。
        勾选目标，如“{ quiz-faster }”。核对列表，开始安装并点击“{ quiz-ok }”确认。
    .note = 没有推荐时，请检查 Modrinth 连接或打开“{ main-nav-catalog }”。
    .open = { tour-open } · { quiz-title }

answers-catalog = 怎么按名称安装模组？
    .words = { main-nav-catalog } 目录 下载 搜索 modrinth 筛选
    .answer = 目录会按游戏版本筛选可用的模组。
    .steps = 在“{ main-nav-catalog }”输入名称，按回车键，打开结果阅读说明。
        点击“{ catalog-install }”，确认前核对附加文件。安装完成后查看“{ main-nav-build }”。
    .note = 没有结果时，请试试“{ catalog-reset }”并检查“{ catalog-hide }”。作者可能暂未支持你的加载器。
    .open = { tour-open } · { main-nav-catalog }

answers-mods = 如何暂时关闭模组？
    .words = { main-nav-build } 启用 禁用 关闭 移除 删除 已安装 jar 更新
    .answer = 关掉开关会保留文件，下次启动时游戏会跳过该模组。
    .steps = 在“{ main-nav-build }”关闭模组旁的开关，阅读有关世界的警告。
        在“{ pages-show-off }”找到它并重新启用。模组页面还有“{ pages-other-versions }”。
        要更新模组，请选择“{ pages-show-updates }”，安装前先查看更新说明。
    .note = 不要打开依赖该模组的世界，否则方块和物品可能永久消失。
    .open = { tour-open } · { main-nav-build }

answers-upgrade = 更新 Minecraft 后模组还能用吗？
    .words = { pages-tab-upgrade } 升级 兼容 更换版本 迁移
    .answer = 可以先检查兼容版本，无需安装。
    .steps = 在“{ main-nav-more }”打开“{ pages-tab-upgrade }”，选择目标版本并点击“{ upgrade-check }”。
        查看哪些模组会被关闭。如果世界依赖它们，请暂缓升级。
    .note = 第三方启动器管理的实例需要在对应启动器里更改版本。
    .open = { tour-open } · { pages-tab-upgrade }

answers-tune = 怎么找到模组设置？
    .words = { settings-all-title } 配置 参数 选项 修改 保存 搜索 config
    .answer = 可以按名称、键名或说明中的关键词搜索。
    .steps = 打开“{ settings-all-title }”，在“{ settings-search }”输入关键词并选择结果。
        修改数值，点击“{ settings-save }”，确认前核对改动。
    .note = 找不到时试试原始键名。如果还没有配置文件，请带着该模组启动一次游戏。
    .open = { tour-open } · { settings-all-title }

answers-map = 如何查看世界地图？
    .words = { main-nav-home } 存档 地形 地图 维度 3d
    .answer = 地图根据这台电脑上保存的地形绘制。
    .steps = 在“{ main-nav-home }”的“{ pages-home-worlds }”中选择一个世界。
        在“{ world-tab-map }”选择维度并放大目标位置。打开“{ world_map-3d }”查看立体地形。
    .note = 未探索区域可能是空白。如果找不到世界，请检查配置和游戏文件夹。
    .open = { tour-open } · { main-nav-home }

answers-trim = 如何缩小世界存档？
    .words = { main-nav-home } 修剪 裁剪 删除 地形 区块 区域 清理
    .answer = 所选区域内的建筑也会被删除。下次到访时地形会重新生成。
    .steps = 关闭游戏，在“{ main-nav-home }”打开世界，选择“{ world-tab-trim }”，逐个检查维度。
        用“{ world_trim-tool-keep }”保护建筑。点击“{ world_trim-go }”，确认前再检查计划。
    .note = “{ history-title }”里的备份可用于撤销，仍会占用空间。删除备份后无法恢复。
    .open = { tour-open } · { main-nav-home }

answers-disk = 怎么释放磁盘空间？
    .words = { space-title } 清理 缓存 备份 删除 空间不足
    .answer = 先查看占用情况。可以从不再需要的旧日志开始。
    .steps = 在“{ space-title }”等待统计完成，找到“{ space-free-title }”。
        点击“{ common-delete-forever }”前核对分组内容。点击“{ space-again }”查看结果。
    .note = 若文件被占用，请关闭游戏。删除备份会永久失去相应的还原机会。
    .open = { tour-open } · { space-title }

answers-packs = 怎么安装 ZIP 资源包？
    .words = { pages-tab-packs } 材质 纹理 声音 压缩包
    .answer = Modivi 会复制并启用资源包，原文件保留。
    .steps = 关闭游戏，在“{ main-nav-build }”选择“{ pages-tab-packs }”，点击“{ pages-build-file-pack }”。
        选择 ZIP 并确认列表。启动后检查纹理或声音。
    .note = 若无法识别，请检查 ZIP 根目录中是否有 pack.mcmeta。可在“{ history-title }”撤销。
    .open = { tour-open } · { pages-tab-packs }

answers-shaders = 怎么启用光影？
    .words = { pages-tab-shaders } 着色器 阴影 光照 iris 画面 zip
    .answer = 需要 Iris 等兼容模组。一次只能启用一个光影包。
    .steps = 关闭游戏，在“{ main-nav-build }”打开“{ pages-tab-shaders }”，点击“{ pages-build-file-shader }”。
        选择 ZIP 并确认，核对开关后启动游戏。
    .note = 若画面没变，请检查 Iris 和加载器。可关闭光影比较帧率。
    .open = { tour-open } · { pages-tab-shaders }

answers-data = 在哪里启用数据包？
    .words = { pages-tab-datapacks } datapack zip 配方 世界
    .answer = 每个世界都有自己的数据包，在 Minecraft 中启用。
    .steps = 在“{ main-nav-build }”打开“{ pages-tab-datapacks }”，核对文件所属的世界。
        创建世界时选择数据包。已有世界若允许命令，可用 /datapack list 查看。
    .note = 拖入 ZIP 无法安装数据包。请检查世界的 datapacks 文件夹。
    .open = { tour-open } · { pages-tab-datapacks }

answers-share = 如何把整合包发给朋友？
    .words = { sharing-title } 分享 接收 传输 wifi 代码 文件 图片 mrpack
    .answer = 可以通过同一 Wi-Fi 网络传输，也可以在聊天里发送文件或图片。
    .steps = 在“{ sharing-title }”选择“{ sharing-give }”。核对内容，点击“{ sharing-wifi-start }”，保持代码窗口打开。
        在另一台电脑上选择“{ sharing-take }”和“{ sharing-take-wifi-find }”，核对代码再点击“{ sharing-take-get }”。
    .note = 找不到时检查网络，或发送 .mrpack 文件，用“{ sharing-take-file-choose }”打开。
    .open = { tour-open } · { sharing-title }

answers-server = 为什么进不了服务器？
    .words = { server-title } 连接 地址 端口 拒绝 联机 好友
    .answer = 将版本和模组与服务器公布的信息进行比较。
    .steps = 在“{ server-title }”选择服务器，或输入地址并点击“{ server-address.check }”。
        核对版本和缺少的模组。改好后再次检查。
    .note = 若无响应，请确认地址和端口。服务器可能隐藏模组列表，版本相同也未必能进入。
    .open = { tour-open } · { server-title }

answers-keys = 一个按键触发两个操作怎么办？
    .words = { keys-title } 冲突 键盘 控制 改键 快捷键
    .answer = 给其中一个操作重新分配按键。
    .steps = 关闭游戏，在“{ keys-title }”找到冲突，点击“{ keys-change-button }”。
        按一个空闲键并选择“{ keys-change-ok }”。下次启动时生效。
    .note = 若还没有设置，请启动游戏再退出。可在“{ history-title }”撤销。
    .open = { tour-open } · { keys-title }

answers-setup = 如何隐藏测试版更新？
    .words = { setup-title } modivi 语言 主题 外观 渠道 alpha beta 设置
    .answer = 更新渠道只影响后续建议，已安装的文件保持不变。
    .steps = 点击齿轮打开“{ setup-title }”，选择“{ pages-tab-mods }”。语言和主题在“{ setupflow-look }”选项卡中。
        在“{ setup-channel-title }”选择“{ setup-channel-release }”并点击“{ setupflow-apply }”。下次检查只显示稳定版。
    .note = 如果更新消失，可能只发布了测试版。可以等待或恢复原渠道。
    .open = { tour-open } · { setup-title }

answers-access = 如何放大文字并减少动画？
    .words = { access-title } 字体 缩放 动效 对比度 辅助功能
    .answer = Modivi 的显示设置独立于游戏。
    .steps = 在“{ main-nav-more }”打开“{ access-title }”。调大“{ access-text }”并检查可读性。
        开启“{ access-calm }”。如果文字和背景难以区分，试试“{ access-contrast }”。
    .note = 如果改回后仍没有动画，请检查系统动画设置。
    .open = { tour-open } · { access-title }

answers-search = 怎么快速打开页面？
    .words = { search-button } 搜索 ctrl k 放大镜 文件 快捷键
    .answer = 全局搜索可查找页面、模组和设置。帮助有独立搜索。
    .steps = 关闭帮助。点击“{ search-button }”或按 { $keys }，输入关键词。
        用方向键选择并按回车键。以 @sodium 开头可限定搜索该模组。
    .note = 搜索设置请至少输入两个汉字。没有结果时检查所选配置。
    .open = { tour-open } · { search-button }
