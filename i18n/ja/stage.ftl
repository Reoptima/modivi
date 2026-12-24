# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] インストールしませんでした: { $names }。ダウンロードできませんでした: { $lost }。これがないと動きません。
   *[old] 元のままにしました: { $names }。ダウンロードできませんでした: { $lost }。これがないと新しいバージョンは動きません。
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] インストールしませんでした: { $names }。ダウンロードしたファイルに問題が見つかりました。{ $problem }
   *[old] 元のままにしました: { $names }。ダウンロードしたファイルに問題が見つかりました。{ $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] インストールしませんでした: { $names }。「{ $name }」の新しいバージョンが必要ですが、入れられませんでした。
   *[old] 元のままにしました: { $names }。「{ $name }」の新しいバージョンが必要ですが、入れられませんでした。
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = 有効のままにしました: { $names }。無効にする理由だった更新が入りませんでした。
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = ゲームは以前のバージョンのままで、何も変わっていません。ダウンロードできなかったもの: { $lost }。
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = ゲームは以前のバージョンのままで、何も変わっていません。ダウンロードしたファイルに問題が見つかりました。{ $problem }
