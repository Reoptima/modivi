# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = 松开文件——我来看看里面有什么

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = 选择你的模组
incoming-kind-mods = 模组（.jar）
incoming-title-packs = 选择资源包
incoming-kind-packs = 资源包（.zip）
incoming-title-shaders = 选择光影
incoming-kind-shaders = 光影（.zip）
incoming-title-pack = 选择整合包文件
incoming-kind-pack = 整合包（.mrpack, .zip）
incoming-title-picture = 选择整合包图片
incoming-kind-picture = 图片（.png, .jpg, .webp, .gif）
incoming-title-world = 选择世界文件
incoming-kind-world = 世界（.mrpack, .zip）

incoming-put-packs = 安装 { $n } 个资源包？
incoming-put-shaders = 安装 { $n } 个光影？
incoming-put-files = 安装 { $n } 个文件？
incoming-put = 安装
incoming-put-note = 一份副本会放进游戏文件夹，你的文件留在原处。{ $kind ->
        [pack] 资源包会马上开启；可以在“{ pages-tab-packs }”列表里关掉。
        [shader] 光影会马上开启（有几个时开启第一个）；可以在“{ pages-tab-shaders }”列表里关掉。
       *[both] 它们会马上开启（光影开启第一个）；可以在“{ pages-tab-packs }”和“{ pages-tab-shaders }”列表里关掉。
    }
incoming-datapack = “{ $file }”是数据包。它要放进世界里，Modivi 还做不到。
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Modivi 不安装这类文件。它认得模组（.jar）、资源包和光影（.zip）、整合包（.mrpack）以及整合包图片。

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = 剪贴板里没有图片。请在聊天里复制整合包图片，然后再按一次。
