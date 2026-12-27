# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Не встановлено: { $names }. Не завантажилося: { $lost }, а без цього працювати не буде.
   *[old] Залишилося як було: { $names }. Не завантажилося: { $lost }, а без цього нові версії не працюють.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Не встановлено: { $names }. У завантажених файлах знайшлася проблема. { $problem }
   *[old] Залишилося як було: { $names }. У завантажених файлах знайшлася проблема. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Не встановлено: { $names }. Потрібна нова версія «{ $name }», а її поставити не вдалося.
   *[old] Залишилося як було: { $names }. Їм потрібна нова версія «{ $name }», а її поставити не вдалося.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Залишилося ввімкненим: { $names }. Оновлення, заради яких це треба було вимкнути, не встановилися.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Гра залишилася на попередній версії, нічого не змінилося. Не завантажилося: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Гра залишилася на попередній версії, нічого не змінилося. У завантажених файлах знайшлася проблема. { $problem }
