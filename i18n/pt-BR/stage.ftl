# Texts of src/stage.rs: what an update left as it was, and why.

# Mods left as they were because a file they need did not download. $names: these mods; $lost: what did not download.
stage-lost = { $what ->
    [new] Não foi instalado: { $names }. Não foi baixado: { $lost }, e sem isso não funciona.
   *[old] Ficou como estava: { $names }. Não foi baixado: { $lost }, e sem isso as novas versões não funcionam.
}
# Mods left as they were because their new files, once downloaded, would bring a problem. $names: these mods; $problem: the problem, a sentence.
stage-problem = { $what ->
    [new] Não foi instalado: { $names }. Os arquivos baixados têm um problema. { $problem }
   *[old] Ficou como estava: { $names }. Os arquivos baixados têm um problema. { $problem }
}
# Mods left as they were because the file of a mod they need could not be replaced. $names: these mods; $name: that mod.
stage-busy = { $what ->
    [new] Não foi instalado: { $names }. É preciso a nova versão de “{ $name }”, e não foi possível colocá-la.
   *[old] Ficou como estava: { $names }. Precisam da nova versão de “{ $name }”, e não foi possível colocá-la.
}
# Mods that were to be switched off for updates, which did not go in after all. $names: these mods.
stage-idle = Ficou ativado: { $names }. As atualizações para as quais era preciso desativar isso não foram instaladas.
# A move to another version of the game did not happen: files did not download. $lost: which.
stage-move-lost = O jogo continua na versão anterior e nada mudou. Não foi baixado: { $lost }.
# The same: the new files, once downloaded, would bring a problem. $problem: the problem, a sentence.
stage-move-problem = O jogo continua na versão anterior e nada mudou. Os arquivos baixados têm um problema. { $problem }
