# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were ($what: old) or not put in (new: none of them was here) because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Не поставлено: { $names }. Не скачалось: { $lost }, а без этого работать не будет.
   *[old] Осталось как было: { $names }. Не скачалось: { $lost }, а без этого новые версии не работают.
}
# Mods left as they were ($what: old) or not put in (new: none of them was here) because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Не поставлено: { $names }. В скачанных файлах нашлась проблема. { $problem }
   *[old] Осталось как было: { $names }. В скачанных файлах нашлась проблема. { $problem }
}
# Mods left as they were ($what: old) or not put in (new: none of them was here) because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Не поставлено: { $names }. Нужна новая версия «{ $name }», а её поставить не вышло.
   *[old] Осталось как было: { $names }. Им нужна новая версия «{ $name }», а её поставить не вышло.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Осталось включённым: { $names }. Обновления, ради которых это нужно было выключить, не встали.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Игра осталась на прежней версии, ничего не изменилось. Не скачалось: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Игра осталась на прежней версии, ничего не изменилось. В скачанных файлах нашлась проблема. { $problem }
