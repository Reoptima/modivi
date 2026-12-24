# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Kurulmadı: { $names }. İndirilemedi: { $lost }; bu olmadan çalışmaz.
   *[old] Olduğu gibi kaldı: { $names }. İndirilemedi: { $lost }; bu olmadan yeni sürümler çalışmaz.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Kurulmadı: { $names }. İndirilen dosyalarda bir sorun bulundu. { $problem }
   *[old] Olduğu gibi kaldı: { $names }. İndirilen dosyalarda bir sorun bulundu. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Kurulmadı: { $names }. “{ $name }” modunun yeni sürümü gerekiyor, o da yerine konamadı.
   *[old] Olduğu gibi kaldı: { $names }. Bunlara “{ $name }” modunun yeni sürümü gerekiyor, o da yerine konamadı.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Açık kaldı: { $names }. Kapatılmasını gerektiren güncellemeler yerine konmadı.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Oyun eski sürümünde kaldı, hiçbir şey değişmedi. İndirilemedi: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Oyun eski sürümünde kaldı, hiçbir şey değişmedi. İndirilen dosyalarda bir sorun bulundu. { $problem }
