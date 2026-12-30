## The question before updating («Обновить N файлов?»). On the left the updates in groups, on the right what is in the way
# The groups' titles, a count beside each.
updating-can = Podem ser atualizados
# While it is not checked which of them go in.
updating-list = Atualizações
# Updates nobody asked for, brought by those that need them. $n: how many were asked for.
updating-needed = { $n ->
        [1] Necessários junto com ele
       *[other] Necessários junto com eles
    }
updating-held = Não dá para atualizar por causa de um conflito
updating-stuck = { $what ->
        [new] Não dá para instalar agora
       *[old] Não dá para atualizar agora
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = Saiu { $ago }
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } para { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = junto com: { $names }
updating-refuses = não funciona com “{ $name }” { $version }
updating-refused = “{ $name }” { $version } não funciona com esta versão
# Under the update of a mod. $name, $version: a mod here whose code calls what this version has not got. $sure: 1 it does not go in because of that, 0 that mod can do without this one.
updating-uses = { $sure ->
        [1] “{ $name }” { $version } usa partes deste mod que esta versão não tem
       *[0] “{ $name }” { $version } usa partes deste mod que esta versão não tem e pode não funcionar direito
    }
updating-needs = { $what ->
        [new] precisa de “{ $name }”, que não dá para instalar agora
       *[old] precisa da versão nova de “{ $name }”
    }
# Under a new mod that is here already.
updating-twice = já está instalado: “{ $name }” { $version }
updating-unread = Não verificado: não foi possível ler o arquivo
# A part of the new version was not read. Said until the file is downloaded and read whole.
updating-parts = Verificado só em parte: não deu para ler antes uma parte do arquivo
# $name: the mod it goes in with, which was not read, or not to the end.
updating-parts-with = Verificado só em parte: precisa de “{ $name }”, que não foi lido por inteiro
# Under the name of a file that is no mod, while there are others in the question.
updating-kind = { $kind ->
        [pack] pacote de recursos
        [shader] shader
       *[datapack] pacote de dados
    }
# Under a mod that is not in the game and comes with the updates. $names: the mods that need it.
updating-new = mod novo, necessário para: { $names }
# The same mod as a screen reader says its tick.
updating-new-line = Instalar { $name } { $version }
# On the right, where an update has its changes, if the mod's own words did not load.
updating-new-about = Você ainda não tem este mod. A descrição dele não carregou.
# Over it: a mod that is not here yet.
updating-about = O que é este mod: { $name }
# The title when not one can be updated.
updating-none = Não dá para atualizar agora
updating-checking = { $what ->
        [new] Verificando se isto funciona com os seus outros mods…
       *[old] Verificando o que pode ser atualizado junto…
    }
# $error: what went wrong.
updating-failed = { $what ->
        [new] Não foi possível verificar se isto funciona com os seus outros mods: { $error }
       *[old] Não foi possível verificar o que pode ser atualizado: { $error }
    }
updating-fine = { $what ->
        [new] Verifiquei: pelo que os próprios mods dizem, nada vai quebrar.
       *[old] Verifiquei: pelo que os próprios mods dizem, depois da atualização nada vai quebrar.
    }
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = { $what ->
        [new] Se você instalar tudo o que está marcado, o jogo não vai abrir: está escrito nos próprios mods.
       *[old] Se você atualizar tudo o que está marcado, o jogo não vai abrir: está escrito nos próprios mods.
    }
# $errors: what went wrong, several joined.
updating-not-read = Não foi possível ler todos os arquivos: { $errors }
# Under it, while a ticked one was not checked to the end.
updating-doubt = Quando os arquivos baixarem, vou verificar tudo. Se eu achar um problema, não troco nada e aviso você.
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Também é preciso: { $names }. Sem { $n ->
        [1] este mod
       *[other] estes mods
    } não dá para atualizar o que você escolheu, por isso já { $n ->
        [1] está marcado
       *[other] estão marcados
    }.
updating-said-on = { $what ->
        [new] Também foi marcado: { $names }. “{ $name }” só pode ser instalado junto com { $n ->
                [1] este mod
               *[other] estes mods
            }.
       *[old] Também foi marcado: { $names }. “{ $name }” só pode ser atualizado junto com { $n ->
                [1] este mod
               *[other] estes mods
            }.
    }
updating-said-off = Também foi desmarcado: { $names }. Sem a versão nova de “{ $name }” não dá para atualizar { $n ->
        [1] este mod
       *[other] estes mods
    }.
# The same where the mod clicked is not in the game yet ($name).
updating-said-with = Também foi marcado: { $names }. “{ $name }” só é necessário junto com isso.
updating-said-without = { $what ->
        [new] Sem marcar “{ $name }” não dá para instalar: { $names }. Isso também foi desmarcado.
       *[old] Sem “{ $name }” não dá para atualizar: { $names }. Isso também foi desmarcado.
    }
# Mods that are not in the game and that nothing ticked needs any more.
updating-said-idle = Também foi desmarcado: { $names }. Sem o resto, não é necessário.
# The card on the right. $n: how many updates.
updating-card = Não dá para atualizar agora por causa de um conflito: { $n }
    .text = As versões novas destes mods não funcionam com o que você tem instalado. Se você atualizar um deles que seja, o jogo não vai abrir. Quando saírem versões sem conflito, eu ofereço a atualização de novo.
# Over the mods in the way. $n: how many.
updating-blockers = { $n ->
        [1] Conflito com este mod:
       *[other] Conflito com estes mods:
    }
# Under such a mod. $n: how many updates.
updating-holds = impede de atualizar: { $n }
# Under a mod in the way, small: a version of it that is not offered would do. $channel: beta or alpha; $version: its number.
updating-beta = { $channel ->
        [alpha] Ele tem uma versão alfa, { $version }, que serve pela descrição.
       *[beta] Ele tem uma versão beta, { $version }, que serve pela descrição.
    } Ofereço essas versões se você as escolher em “{ setup-title }” → “{ setup-channel-title }”.
updating-blocker-needed = Outros mods precisam deste, por isso não dá para desativar
updating-blocker-both = { $what ->
        [new] Não é só este mod que atrapalha
       *[old] Não é só este mod que segura estas atualizações
    }
# The button beside it.
updating-off = Desativar e atualizar { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = será desativado
updating-keep = Não desativar
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Não dá para atualizar agora: { $n }
# On the right until one is picked.
updating-pick = { $what ->
        [new] Clique em um mod à esquerda: o que ele é ou as novidades dele aparecem aqui.
       *[old] Clique em um nome à esquerda: as novidades aparecem aqui.
    }
# At the bottom, beside the buttons.
updating-back = Dá para desfazer tudo em “{ history-title }”
# In «Поставить «N»?».
# Over the mods that are not here yet; how many is said beside it.
updating-new-mods = Mods novos
# Over the updates that come along. $n: how many new mods were asked for.
updating-along = { $n ->
        [1] Atualizados junto com ele
       *[other] Atualizados junto com eles
    }
# Under one of them, small. $names: the mods that need it.
updating-wanted = a versão nova é necessária para: { $names }
