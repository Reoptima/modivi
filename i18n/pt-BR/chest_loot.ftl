# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = Ver o que tem dentro
    .tip = O Modivi calcula o saque do mesmo jeito que o jogo fará quando for aberto.
chest_loot-fair = No jogo limpo o Modivi não conta o que há nos recipientes ainda não abertos. O jogo limpo é desativado pelo botão “Jogo limpo” no mapa.
# Suspicious sand or gravel.
chest_loot-unbrushed = Ninguém escavou ainda.

## What the game will put there
chest_loot-sealed = Ainda não aberto. Quando for aberto, dentro vai ter isto.
chest_loot-brushed = Escavado com um pincel, vai soltar:
chest_loot-hover = Quando for aberto, dentro vai ter:
# Under a thing the game will put there.
chest_loot-coming = Vai aparecer aqui quando for aberto.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Vai ter: { $what }
chest_loot-nothing = Quando for aberto, vai estar vazio.
# The title's tip: $id, a loot table's name.
chest_loot-table = Tabela de saque: { $id }
chest_loot-anyone = Não importa quem abrir: um jogador, um funil ou uma explosão.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Calculado sem sorte. Se quem abrir tiver o efeito Sorte, o resultado será outro.
chest_loot-code = { $n ->
        [one] O mod { $mods } pode adicionar aqui coisas próprias: elas não aparecem, e então o resto vai para outros espaços.
       *[other] Os mods { $mods } podem adicionar aqui coisas próprias: elas não aparecem, e então o resto vai para outros espaços.
    }
chest_loot-code-any = { $n ->
        [one] Pode ser diferente: { $mods } muda o saque pelo código, e em quais recipientes não dá para saber pelos arquivos.
       *[other] Pode ser diferente: { $mods } mudam o saque pelo código, e em quais recipientes não dá para saber pelos arquivos.
    }
chest_loot-rule = { $n ->
        [one] Pode ser diferente: a tabela tem uma regra do mod { $mods } que o Modivi não conhece.
       *[other] Pode ser diferente: a tabela tem regras dos mods { $mods } que o Modivi não conhece.
    }
# $tables, loot tables' names, $n of them.
chest_loot-old = { $n ->
        [one] A tabela de itens { $tables } foi escrita para versões antigas: o jogo pula parte das regras dela, e o Modivi calcula igual.
       *[other] As tabelas de itens { $tables } foram escritas para versões antigas: o jogo pula parte das regras delas, e o Modivi calcula igual.
    }
chest_loot-items = Pode ser diferente: os encantamentos de um item de mod dependem das propriedades dele, e elas não estão nos arquivos.
chest_loot-map = Para onde o mapa leva, o jogo decide quando for aberto. Se não houver um lugar adequado, não haverá mapa.
chest_loot-biome = Pode ser diferente: a tabela olha o bioma, e o bioma deste lugar não pode ser lido.
chest_loot-opener = Pode ser diferente: o que sai depende de quem abrir.
chest_loot-world = Pode ser diferente: o que sai depende do mundo no momento em que for aberto: clima, hora, estruturas.
chest_loot-odd = Pode ser diferente: a tabela tem uma regra que o Modivi calcula de outro jeito que o jogo.
chest_loot-lost = { $n ->
        [one] Mais { $n } item não vai caber: o jogo não vai colocá-lo.
       *[other] Mais { $n } itens não vão caber: o jogo não vai colocá-los.
    }
chest_loot-loose = Como o jogo vai distribuir isso nos espaços não dá para saber antes: o recipiente de um mod tem seu próprio número de espaços.

## What is not known
chest_loot-seed = O que tem dentro não dá para saber antes: o jogo escolhe quando for aberto.
chest_loot-seed-brushed = O que tem nele não dá para saber antes: o jogo escolhe quando for escavado.
chest_loot-version = Para o Minecraft { $version } o Modivi ainda não sabe calcular o saque antes.
# $id, a loot table's name.
chest_loot-missing = A tabela de itens { $id } não está nem no jogo nem nos mods: o mais provável é que fique vazio.
chest_loot-broken = O Modivi não conseguiu ler a tabela de itens { $id }: o que tem dentro não dá para saber aqui.
# $list, things' names.
chest_loot-could = Pode ter: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n ->
        [one] Mais { $n } recipiente ainda não aberto: ver o que tem dentro
       *[other] Mais { $n } recipientes ainda não abertos: ver o que tem dentro
    }
# While what they hold is drawn.
chest_loot-find-drawing = { $n ->
        [one] Calculando o que há em { $n } recipiente ainda não aberto…
       *[other] Calculando o que há em { $n } recipientes ainda não abertos…
    }
# A place of what was found; $name, the container.
chest_loot-place = { $name }: ninguém abriu ainda
chest_loot-place-brushed = Areia ou cascalho suspeito: ninguém escavou ainda
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Pode ser diferente
