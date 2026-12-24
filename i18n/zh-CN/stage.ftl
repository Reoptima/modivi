# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] 未安装：{ $names }。未能下载：{ $lost }，缺少它就无法运行。
   *[old] 保持原样：{ $names }。未能下载：{ $lost }，缺少它，新版本无法运行。
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] 未安装：{ $names }。下载的文件中发现了问题。{ $problem }
   *[old] 保持原样：{ $names }。下载的文件中发现了问题。{ $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] 未安装：{ $names }。需要“{ $name }”的新版本，但新版本没能放入。
   *[old] 保持原样：{ $names }。它们需要“{ $name }”的新版本，但新版本没能放入。
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = 保持启用：{ $names }。原本要为之停用它们的更新没有装上。
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = 游戏仍为原来的版本，没有任何改动。未能下载：{ $lost }。
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = 游戏仍为原来的版本，没有任何改动。下载的文件中发现了问题。{ $problem }
