versions-title = 「{ $name }」のバージョン

versions-hint = バージョンをクリックすると、何が新しいか見られます。新しいものがおかしいときは、前のものに戻せます。
    .new = バージョンをクリックすると、何が新しいか見られます。「おすすめ」は「{ catalog-install }」ボタンが入れるものです。

versions-changes = { $version }の変更点
versions-author = 作者のリリースノートより
versions-pending = 置き換える前に、ModiviがファイルとオンのModを確認します。
versions-choose = { $version }を選択…
versions-loading = どんなバージョンがあるか調べています…

versions-failed = うまくいきませんでした：{ $error }

versions-none = Modrinthには、あなたのゲームに合うバージョンがありません。

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = 確認で問題が見つからなくても、古いバージョンでは一部のModが動かない場合があります。
versions-unknown-file = Modrinthで「{ $name }」を確認できなかったため、Modを置き換えられません。
versions-unchecked = 互換性を確認できませんでした。Modrinthへの接続、ゲームのバージョン、Modの種類、更新チャンネルを確認してください。ファイルは変更していません。
versions-changed = ゲームまたはファイルが変わりました。もう一度確認し、バージョンを選び直してください。
versions-requires = { $what ->
        [version] 「{ $name }」にはMod「{ $mod }」のバージョン{ $version }が必要です。
        [other] 「{ $name }」にはMod「{ $mod }」の特定のバージョンが必要です。どのバージョンかは確認できませんでした。
        [mod] 「{ $name }」にはMod「{ $mod }」が必要ですが、オンになっているModの中にありません。
       *[nothing] 「{ $name }」にはModrinthのModがもう1つ必要です。名前は確認できませんでした。
    }

versions-newer = あなたのより新しい · { $n }

versions-now = 今入っているもの

versions-older = 古いもの

versions-beta = ベータ
    .tip = 試用版です。作者がまだ確かめているところで、おかしなところがあるかもしれません。

versions-alpha = アルファ
    .tip = 初期の試用版です。作者が確かめ始めたばかりで、おかしなところがよくあるかもしれません。

versions-row = { $version }{ $tag }、{ $date }

versions-brings = { $version }にアップデートすると新しくなること

versions-takes = { $version }に戻すとなくなること

versions-own = { $version }で新しくなったこと

versions-is-now = このバージョンが今入っています

versions-update = { $version }にアップデート

versions-back = { $version }に戻す…
    .tip = 今入っているものはバックアップに入ります。「{ history-title }」で戻せます。

versions-pin = 固定して、「{ pages-update-all }」で変わらないようにする

versions-all = あなたのゲーム用

versions-variants = { $n }種類

versions-advised = おすすめ

versions-variant = 種類
    .pick = このバージョンにはファイルがいくつかあります。入れるものを選んでください。どれが必要かはModiviにはわかりません。
    .switch = 「{ $variant }」を入れる

versions-install = このバージョンを入れる

versions-hold = 自動でアップデートしない
    .tip = { care-pin-tip } { care-pin-update-tip }
