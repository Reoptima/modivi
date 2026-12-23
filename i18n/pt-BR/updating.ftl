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
updating-stuck = Não dá para atualizar agora
# Under «Можно обновить»: every one of them came out today; .ticked: when they are ticked.
updating-today = [saíram há menos de um dia](term-fresh), por isso não estão marcadas
    .ticked = [saíram há menos de um dia](term-fresh)
# Only some of them. $n: how many.
updating-today-some = { $n } sem marcar: { $n ->
        [1] [saiu há menos de um dia](term-fresh)
       *[other] [saíram há menos de um dia](term-fresh)
    }
# Under a mod whose new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
updating-fresh = [Saiu { $ago }](term-fresh)
# At the right of a mod's name: the version here and the new one.
updating-versions = { $from } para { $to }
# Under a mod's name, small. $names: a few mods' names, then "and 3 more"; $name, $version: a mod here.
updating-with = junto com: { $names }
updating-refuses = não funciona com “{ $name }” { $version }
updating-refused = “{ $name }” { $version } não funciona com esta versão
updating-needs = precisa da versão nova de “{ $name }”
updating-unread = Não verificado: não foi possível ler a versão nova
# The title when not one can be updated.
updating-none = Não dá para atualizar agora
updating-checking = Verificando o que pode ser atualizado junto…
# $error: what went wrong.
updating-failed = Não foi possível verificar o que pode ser atualizado: { $error }
updating-fine = Verifiquei: pelo que os próprios mods dizem, depois da atualização nada vai quebrar.
# In red: ones that cannot be updated were ticked by hand.
updating-breaks = Se você atualizar tudo o que está marcado, o jogo não vai abrir: está escrito nos próprios mods.
# $errors: what went wrong, several joined.
updating-not-read = Não foi possível ler todas as versões novas: { $errors }
# On the right: what Modivi ticked or unticked itself, and why. $n: how many are in $names; $name: the one clicked.
updating-said-added = Também é preciso: { $names }. Sem { $n ->
        [1] este mod
       *[other] estes mods
    } não dá para atualizar o que você escolheu, por isso já { $n ->
        [1] está marcado
       *[other] estão marcados
    }.
updating-said-on = Também foi marcado: { $names }. “{ $name }” só pode ser atualizado junto com { $n ->
        [1] este mod
       *[other] estes mods
    }.
updating-said-off = Também foi desmarcado: { $names }. Sem a versão nova de “{ $name }” não dá para atualizar { $n ->
        [1] este mod
       *[other] estes mods
    }.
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
updating-blocker-needed = Outros mods precisam deste, por isso não dá para desativar
updating-blocker-both = Não é só este mod que segura estas atualizações
# The button beside it.
updating-off = Desativar e atualizar { $n }
# Under it once that was pressed, and the way back.
updating-goes-off = será desativado
updating-keep = Não desativar
# The other card: the loader is old, or a mod is lacking; a sentence and a button for each follow.
updating-lacking = Não dá para atualizar agora: { $n }
# On the right until a mod is picked.
updating-pick = Clique em um mod à esquerda: as novidades dele aparecem aqui.
# At the bottom, beside the buttons.
updating-back = Dá para desfazer tudo em “{ history-title }”
