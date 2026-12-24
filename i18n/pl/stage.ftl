# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Nie zainstalowano: { $names }. Nie pobrano: { $lost }, a bez tego to nie działa.
   *[old] Zostało jak było: { $names }. Nie pobrano: { $lost }, a bez tego nowe wersje nie działają.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Nie zainstalowano: { $names }. W pobranych plikach jest problem. { $problem }
   *[old] Zostało jak było: { $names }. W pobranych plikach jest problem. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Nie zainstalowano: { $names }. Potrzebna jest nowa wersja „{ $name }”, a nie udało się jej wstawić.
   *[old] Zostało jak było: { $names }. Potrzebują nowej wersji „{ $name }”, a nie udało się jej wstawić.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Zostało włączone: { $names }. Aktualizacje, dla których trzeba było to wyłączyć, nie zostały wstawione.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Gra została na poprzedniej wersji, nic się nie zmieniło. Nie pobrano: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Gra została na poprzedniej wersji, nic się nie zmieniło. W pobranych plikach jest problem. { $problem }
