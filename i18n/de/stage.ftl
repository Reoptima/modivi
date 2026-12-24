# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Nicht installiert: { $names }. Nicht heruntergeladen: { $lost }; ohne das läuft es nicht.
   *[old] Unverändert geblieben: { $names }. Nicht heruntergeladen: { $lost }; ohne das laufen die neuen Versionen nicht.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Nicht installiert: { $names }. In den heruntergeladenen Dateien gibt es ein Problem. { $problem }
   *[old] Unverändert geblieben: { $names }. In den heruntergeladenen Dateien gibt es ein Problem. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Nicht installiert: { $names }. Dafür ist die neue Version von „{ $name }“ nötig, und die ließ sich nicht einsetzen.
   *[old] Unverändert geblieben: { $names }. Sie brauchen die neue Version von „{ $name }“, und die ließ sich nicht einsetzen.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Eingeschaltet geblieben: { $names }. Die Updates, für die das ausgeschaltet werden sollte, wurden nicht eingesetzt.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Das Spiel bleibt auf der alten Version, nichts wurde geändert. Nicht heruntergeladen: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Das Spiel bleibt auf der alten Version, nichts wurde geändert. In den heruntergeladenen Dateien gibt es ein Problem. { $problem }
