# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = Buscar: item, criatura, estrutura, x z
# Over the list while nothing is typed.
world_find-tip = Digite o que procurar ou um lugar: 120 −340
world_find-none = Nada encontrado
    .text = Tente outra palavra ou um lugar: 120 −340
world_find-reading = O mundo ainda está sendo lido: vai aparecer mais
# The first line when a place is typed.
world_find-go = Ir para x { $x }, z { $z }
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name } ({ $n } { $n ->
        [one] chunk
       *[other] chunks
    })
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = Blocos
world_find-blocks-all = no mundo inteiro
world_find-blocks-twin = Junto com “{ $name }”
world_find-blocks-tip = Procurar um bloco no mundo inteiro: o Modivi lê todos os chunks desta dimensão que o jogo já criou e mostra no mapa onde ele está.
world_find-blocks-more = Mais { $n }: digite uma palavra mais exata
world_find-blocks-fair = No jogo limpo, blocos não são procurados no mundo inteiro
    .tip = O jogo limpo mostra só o que os jogadores puderam ver por conta própria. Ele é desativado pelo botão “Jogo limpo” no mapa.

world_find-blocks-stop = { common-stop }
    .tip = O que foi encontrado fica no mapa
world_find-blocks-tick = Selecionar para procurar junto com outros ({ $keys })
world_find-blocks-hint = — marque com as caixinhas ({ $keys }) para procurar vários de uma vez
world_find-blocks-find = Procurar os selecionados ({ $n })
    .tip = Procurar os blocos selecionados no mundo inteiro: os lugares de todos numa lista só, do mais próximo ao mais distante
world_find-blocks-most = Não dá para procurar mais de { $n } de uma vez
world_find-said-block = { $name }, { $on ->
        [yes] marcado
       *[other] desmarcado
    }. Selecionados: { $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = Mostrando: { $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] Lugar mais próximo
        [place] Lugar mais próximo
        [spawner] Mais próximo
       *[other] Mais próxima
    }
    .tip = { $player ->
        [yes] O mais perto do jogador
       *[other] O mais perto do centro do mapa
    }
world_find-back = Lugar anterior
    .tip = { $player ->
        [yes] Um pouco mais perto do jogador
       *[other] Um pouco mais perto
    }
world_find-next = Próximo lugar
    .tip = { $player ->
        [yes] Um pouco mais longe do jogador
       *[other] Um pouco mais longe
    }
world_find-at = { $k } de { $n }
world_find-said = { $what } — { $k } de { $n }
world_find-round = Esse era o mais distante, de novo o mais próximo
    .back = Esse era o mais próximo, agora o mais distante
world_find-off = Parar de mostrar

## Structures: their sections by where they come from, their variants
world_find-source-game = Estruturas do jogo
# $name: a datapack's name (its folder or file).
world_find-source-pack = Pacote de dados “{ $name }”
world_find-source-unknown = Mod ou pacote de dados não encontrado
    .tip = Estas estruturas ficaram no mundo de um mod ou pacote de dados que não está mais na pasta do jogo.
# On hovering a structure whose name is made from its id.
world_find-from-id = O mod não dá nome a esta estrutura: ele vem do nome dela nos arquivos.
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = Comum
world_find-variant-n = Variante { $n }
world_find-variant-mountain = Montanhas
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] Verão
        [winter] Inverno
        [autumn] Outono
       *[spring] Primavera
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }: { $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = Clique em uma: mostro todas no mapa

world_find-things-reading = Lendo os baús do mundo: { $n }%
world_find-things-full = Este mundo tem itens demais: nem todos estão aqui
world_find-sells = Vendem: { $name }
world_find-buys = Compram: { $name }
world_find-from = { $many ->
        [one] por { $n } { $n ->
            [one] esmeralda
           *[other] esmeraldas
        }
       *[other] a partir de { $n } { $n ->
            [one] esmeralda
           *[other] esmeraldas
        }
    }
world_find-xyz = x { $x }, z { $z }, altura { $y }
world_find-away = a { $n } { $n ->
        [one] bloco
       *[other] blocos
    }
world_find-spot-n = { $n } · { $at }
world_find-spot-price = { $n } { $n ->
        [one] esmeralda
       *[other] esmeraldas
    } · { $at }
world_find-then-mobs = Depois, o que as criaturas carregam, da mais próxima à mais distante
world_find-more-places = { $n ->
        [one] Mais { $n } lugar
       *[other] Mais { $n } lugares
    }
world_find-more-kinds = E mais { $n }: digite uma palavra mais exata
world_find-ahead = Olhar adiante
    .tip = O que os próximos aldeões vão vender, calculado pela semente do mundo
world_find-ahead-line = { $work }, { $level }, n.º { $n } · { $price }

world_find-hidden = Mais { $n } — em outros mods
world_find-show-all = Mostrar tudo
world_find-at-tip = Digite @ e o nome de um mod para buscar só nele
world_find-funnel = { suggest-title }
world_find-funnel-of = Buscar só em um mod: { $name }
world_find-ticks = Buscar só em mods
    .text = O número: quanto seria encontrado no mod
world_find-only-mods = Só do mod:
world_find-without-mods = Sem o mod:
world_find-unfilter = Tirar filtro
world_find-unfilter-one = Tirar filtro: { $name }
world_find-no-mod = Não há nenhum mod “{ $name }” neste mundo
world_find-mod-empty = Nada neste mundo vem do mod “{ $name }”
