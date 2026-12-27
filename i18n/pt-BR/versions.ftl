versions-title = Versões de “{ $name }”

versions-hint = Clique numa versão para ver o que ela tem de novo. Se a nova der problema, dá para voltar para a anterior.
    .new = Clique em uma versão para ver o que ela traz de novo. “Recomendada” é a que o botão “{ catalog-install }” coloca.

versions-changes = Mudanças na versão { $version }
versions-author = Segundo as notas do autor
versions-pending = Antes da troca, o Modivi verificará o arquivo e os mods ativos.
versions-choose = Escolher { $version }…
versions-loading = Vendo quais versões existem…

versions-failed = Não foi possível: { $error }

versions-none = O Modrinth não tem versões para o seu jogo.

# Returning to an older mod. $name: the mod, or the older version of it wanted ("Sodium 0.6.1"); $mod: the mod it needs;
# $version: the version it needs of it. $what: "version" (both are known), "other" (which version is not known),
# "mod" (any version will do, the mod is not there), "nothing" (Modrinth did not tell the name).
versions-risk = Alguns mods podem não funcionar com a versão antiga, mesmo que a verificação não encontre problemas.
versions-unknown-file = Não foi possível verificar “{ $name }” no Modrinth. Sem essa verificação, o mod não pode ser substituído.
versions-unchecked = Não foi possível confirmar a compatibilidade. Confira a conexão com o Modrinth, a versão do jogo, a variante do mod e o canal de atualizações. O arquivo não foi substituído.
versions-changed = O jogo ou seus arquivos mudaram. Verifique de novo e escolha a versão novamente.
versions-requires = { $what ->
        [version] “{ $name }” precisa do mod “{ $mod }” exatamente na versão { $version }.
        [other] “{ $name }” precisa de uma versão específica do mod “{ $mod }”. Não foi possível descobrir qual.
        [mod] “{ $name }” precisa do mod “{ $mod }”, e ele não está entre os ativados.
       *[nothing] “{ $name }” precisa de mais um mod do Modrinth. Não foi possível descobrir o nome dele.
    }

versions-newer = Mais novas que a sua · { $n }

versions-now = Instalada agora

versions-older = Mais antigas

versions-beta = beta
    .tip = Versão de teste: o autor ainda está conferindo, pode dar problema.

versions-alpha = alfa
    .tip = Versão de teste inicial: o autor mal começou a conferir, pode dar problema com frequência.

versions-row = { $version }{ $tag }, { $date }

versions-brings = O que há de novo se atualizar para { $version }

versions-takes = O que some se voltar para { $version }

versions-own = O que há de novo em { $version }

versions-is-now = Esta é a versão instalada agora

versions-update = Atualizar para { $version }

versions-back = Voltar para { $version }…
    .tip = A que está instalada agora vai para o backup; dá para trazê-la de volta em “{ history-title }”

versions-pin = Fixar, para que “Atualizar tudo” não mexa nela

versions-all = Para o seu jogo

versions-variants = { $n } { $n ->
        [one] variante
       *[other] variantes
    }

versions-advised = recomendada

versions-variant = Variante
    .pick = Esta versão vem em vários arquivos. Escolha qual instalar: o Modivi não sabe de qual você precisa.
    .switch = Instalar a variante “{ $variant }”

versions-install = Instalar esta versão

versions-hold = Não atualizar automaticamente
    .tip = { care-pin-tip } { care-pin-update-tip }
