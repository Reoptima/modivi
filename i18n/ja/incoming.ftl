# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = ファイルをはなしてください。中身を見てみます

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = 自分のModをえらぶ
incoming-kind-mods = Mod (.jar)
incoming-title-packs = リソースパックをえらぶ
incoming-kind-packs = リソースパック（.zip）
incoming-title-shaders = シェーダーをえらぶ
incoming-kind-shaders = シェーダー（.zip）
incoming-title-pack = Modパックのファイルをえらぶ
incoming-kind-pack = Modパック（.mrpack, .zip）
incoming-title-picture = Modパックの画像をえらぶ
incoming-kind-picture = 画像（.png, .jpg, .webp, .gif）
incoming-title-world = ワールドのファイルをえらぶ
incoming-kind-world = ワールド（.mrpack, .zip）

incoming-put-packs = リソースパックを { $n }個入れますか？
incoming-put-shaders = シェーダーを { $n }個入れますか？
incoming-put-files = ファイルを { $n }個入れますか？
incoming-put = 入れる
incoming-put-note = ゲームのフォルダーにコピーが入り、あなたのファイルはそのまま残ります。{ $kind ->
        [pack] リソースパックはすぐに有効になります。止めるのは「{ pages-tab-packs }」の一覧でできます。
        [shader] シェーダーはすぐに有効になります（いくつかあるときは最初のもの）。止めるのは「{ pages-tab-shaders }」の一覧でできます。
       *[both] すぐに有効になります（シェーダーは最初のもの）。止めるのは「{ pages-tab-packs }」と「{ pages-tab-shaders }」の一覧でできます。
    }
incoming-datapack = 「{ $file }」はデータパックです。ワールドに入れるものなので、Modivi はまだ入れられません。
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = このようなファイルは Modivi では入れられません。わかるのは、Mod（.jar）、リソースパックとシェーダー（.zip）、Modパック（.mrpack）、Modパックの画像です。

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = クリップボードに画像がありません。チャットでModパックの画像をコピーして、もう一度おしてください。
