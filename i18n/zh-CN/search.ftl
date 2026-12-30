# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = 搜索
    .tip = 什么都能找：页面、模组或模组的某项设置（{ $keys }）
search-hint = 想找什么？页面、模组或设置
search-start = 比如：“卡顿”“Sodium”“雾”或“撤销”。
search-nothing = 什么也没找到。换个词试试，或者去 Modrinth 上找。
search-reading = 正在读取模组的设置……
search-layout = 好像开着别的键盘布局。正在搜索“{ $query }”。
search-group-places = 页面和操作
search-group-items = 已安装
search-more = 还有 { $n } 个：显示
search-modrinth = 在 Modrinth 上搜索“{ $query }”
    .sub = 适合你的游戏的新模组
search-keys-pick = 选择
search-keys-open = 打开
search-keys-close = 关闭
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] 资源包
    [shader] 光影
    [datapack] 数据包
    [plugin] 插件
    [library] 前置库
   *[mod] 模组
}
search-off = 已关闭
search-on-value = 开
search-off-value = 关

## Where each place is in the window: under its name

search-spot-menu = 菜单
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = 我的游戏：能不能玩
    .words = 主页 首页 检查 问题 错误 全部修复 准备好 世界 能不能玩
search-go-mods = 我的模组
    .words = 整合包 列表 已安装 启用 关闭 移除 删除 前置库 依赖
search-go-updates = 更新
    .words = 全部更新 新版本 过时 { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = 已关闭的模组
    .words = 禁用 关掉 不工作
search-go-packs = { pages-tab-packs }
    .words = 材质包 纹理 图片 声音
search-go-shaders = { pages-tab-shaders }
    .words = 光影包 阴影 光照 画面 好看 Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = 世界
search-go-catalog = { main-nav-catalog }
    .words = 新模组 目录 下载 安装 添加 Modrinth 资源包 光影
search-go-crashes = { main-nav-crashes }
    .words = 闪退 崩了 打不开 启动不了 报错 坏了
search-go-more = { main-nav-more }
    .words = 其他 其余 菜单
search-go-upgrade = { pages-tab-upgrade }
    .words = 更新游戏 换版本 Minecraft 我的世界 MC
search-go-speed = { speed-title }
    .words = 卡 卡顿 掉帧 慢 fps 帧数 加速 优化 性能 渲染距离 视距 Sodium Lithium 内存 运存 RAM
search-go-keys = { keys-title }
    .words = 控制 键位 快捷键 按钮 冲突 同一个键 两个操作 改键
search-go-server = { more-server }
    .words = 服务器 多人游戏 加入 连接 能不能进 服务器模组
search-go-own-server = { own_server-title }
    .words = 我的服务器 自己的服务器 服务器文件夹 server.properties eula 服务器模组 同步 改得和我一样 Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = 给 发送 保存 文件 mrpack 图片 Wi-Fi 导出 模组列表
search-go-take = 获取别人的整合包
    .words = 接收 导入 打开 文件 mrpack 图片 Wi-Fi 朋友
search-go-world = { world_share-title }
    .words = 分享世界 发送世界 保存世界 地图 存档 朋友
search-go-history = { history-title }
    .words = 修改记录 撤销 还原 回退 备份 改了什么 历史
search-go-cleaning = { space-title }
    .words = 磁盘空间 腾出空间 清除 删除旧的 备份 日志 报告 缓存
search-go-access = { access-title }
    .words = 辅助功能 无障碍 大字 字体 太小 看不清 对比度 高对比度 讲述人 屏幕阅读器 NVDA 动画 运动 通知 消息
search-go-settings = Modivi 设置
    .words = 选项 程序 测试版 版本
search-go-memory = { setup-memory-title }
    .words = 内存 RAM 运存 GB 内存不足 分配
search-go-language = 窗口语言
    .words = 语言 翻译 中文 英文 language
search-go-update = Modivi 版本与更新
    .words = 更新 Modivi 检查更新 版本 版本号 测试版 新版本
search-go-playful = { setup-playful }
    .words = 动画 动效 移动 好玩 活泼 弹跳 火花 勾选 关闭动画
search-go-festive = { setup-festive }
    .words = 节日 新年 冬天 雪 圣诞 去掉雪 关闭雪
search-go-card = { setup-card-title }
    .words = 显卡 图形 gpu nvidia geforce rtx intel amd radeon 3d 流畅 电池
search-go-parts = { setup-parts }
    .words = 下载 很慢 卡住 停住 中断 下不动 分块
search-go-folder = { more-folder }
    .words = 打开文件夹 .minecraft 资源管理器 文件
search-go-tune = { settings-all-title }
    .words = 配置 config 模组选项 光影设置
search-go-tour = { setup-tour-title }
    .words = 帮助 怎么用 提示 教程 在哪里
search-go-play = 开始游戏
    .words = 启动游戏 运行 启动器 开始
search-go-check = 重新检查
    .words = 再检查一次 再次检查 刷新 检查模组
search-go-quiz = { quiz-title }
    .words = 问卷 挑选 装什么 开始玩模组 入门套装 Fabric NeoForge 加载器 和朋友玩的模组 光影 地图
search-go-tips = { tour-tips }
    .words = 提示 帮助 教程 导览 分组 更多 世界 地图
search-go-news = { tour-news }
    .words = 新功能 更新内容 文章 功能 图片 版本 关于
search-go-support = { support-title }
    .words = 支持 帮助 星标 点赞 star github 链接 介绍 分享 捐赠 赞助 ko-fi kofi patreon 想法 建议 反馈
search-go-game = 选择游戏
    .words = 游戏版本 配置 启动器 Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = AI 人工智能 claude chatgpt codex mcp 连接
search-go-wait = { setup-wait-title }
    .words = 等待 等 秒 计时 倒计时 删除 立刻 按钮 不等待

search-at-tip = 输入 @ 和模组名，只在这个模组里找。
search-no-mod = 没有安装叫“{ $name }”的模组。
search-mod-nothing = 这个模组里没找到。换个词试试。
