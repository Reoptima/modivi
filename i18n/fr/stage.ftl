# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Non installé : { $names }. Non téléchargé : { $lost }, et sans cela rien ne fonctionne.
   *[old] Resté tel quel : { $names }. Non téléchargé : { $lost }, et sans cela les nouvelles versions ne fonctionnent pas.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Non installé : { $names }. Les fichiers téléchargés posent un problème. { $problem }
   *[old] Resté tel quel : { $names }. Les fichiers téléchargés posent un problème. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Non installé : { $names }. Il faut la nouvelle version de « { $name } », et elle n’a pas pu être mise en place.
   *[old] Resté tel quel : { $names }. Il faut la nouvelle version de « { $name } », et elle n’a pas pu être mise en place.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Resté activé : { $names }. Les mises à jour pour lesquelles il fallait désactiver cela n’ont pas été installées.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = Le jeu reste sur son ancienne version et rien n’a changé. Non téléchargé : { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = Le jeu reste sur son ancienne version et rien n’a changé. Les fichiers téléchargés posent un problème. { $problem }
