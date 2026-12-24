# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] No se instaló: { $names }. No se descargó: { $lost }, y sin eso no funciona.
   *[old] Se quedó como estaba: { $names }. No se descargó: { $lost }, y sin eso las nuevas versiones no funcionan.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] No se instaló: { $names }. Los archivos descargados tienen un problema. { $problem }
   *[old] Se quedó como estaba: { $names }. Los archivos descargados tienen un problema. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] No se instaló: { $names }. Hace falta la nueva versión de «{ $name }», y no se pudo poner.
   *[old] Se quedó como estaba: { $names }. Necesitan la nueva versión de «{ $name }», y no se pudo poner.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Se quedó activado: { $names }. Las actualizaciones por las que había que desactivarlo no se pusieron.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = El juego sigue en su versión anterior y nada ha cambiado. No se descargó: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = El juego sigue en su versión anterior y nada ha cambiado. Los archivos descargados tienen un problema. { $problem }
