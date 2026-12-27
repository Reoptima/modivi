# Texts of src/world_layers.rs: what the map shows over its colours, its legend, the map as a picture.

## The map's side: colours and height
world_layers-colors = Cores do mapa
world_layers-colors-blocks = Blocos
    .tip = O mundo visto de cima: grama, água, areia, neve.
world_layers-colors-time = Onde os jogadores estiveram
    .tip = Quanto mais quente a cor, mais tempo os jogadores ficaram aqui. Lugares cinza: ninguém ficou ali.
world_layers-colors-age = Quando jogadores estiveram aqui por último
    .tip = Só os lugares onde jogadores estiveram: claros, há pouco; escuros, há muito (pelo dia em que o jogo salvou o lugar pela última vez). Onde ninguém ficou: cinza.
world_layers-colors-size = Espaço em disco
    .tip = Quanto espaço em disco cada chunk ocupa. Os mais claros são os mais pesados.
world_layers-colors-edges = Bordas inacabadas
    .tip = Os chunks laranja são os que o jogo só começou a criar, na borda do mundo por onde alguém passou. Podem sair sem perder nada: o jogo os termina quando alguém chega.
world_layers-colors-biome = Biomas
# The switches of what the map shows over its colours; the indented ones belong to the one above them.
world_layers-layers = No mapa
world_layers-layer-marks = Jogadores
world_layers-layer-more-marks = Camas, mortes e marcadores
world_layers-layer-opened = Baús abertos
    .tip = Baús e barris que os jogadores abriram e esvaziaram: rastros de que estiveram aqui. O número à direita: em quantos chunks eles estão.
world_layers-layer-structures = { world_side-structures }
world_layers-at-height = Só aparecem as que estão na altura Y { $y }
world_layers-layer-deep = Estruturas subterrâneas
    .tip = Minas, cidades ancestrais, fortalezas e outras estruturas debaixo da terra, tracejadas. Com o mapa cortado, só aparecem as estruturas na altura dele, com ou sem esta opção.
world_layers-layer-spawners = Geradores de criaturas
    .tip = Gaiolas escuras: lugares onde aparecem criaturas. Aparecem quando o mapa está aproximado.
world_layers-layer-finds = { world-finds }
world_layers-more = Mais
    .tip = O que se usa menos: baús abertos, estruturas subterrâneas, geradores de criaturas.
# A layer greyed in fair play, on hovering it.
world_layers-fair-hidden = Oculto no jogo limpo
# The game's keys, as switches under «Ещё».
world_layers-f3 = Detalhes junto ao ponteiro (F3)
    .tip = Como a tela de depuração do jogo (F3): coordenadas do bloco, chunk, arquivo de região e bioma junto ao ponteiro.
world_layers-borders = Bordas dos chunks (F3+G)
    .tip = Como F3+G no jogo: a grade de chunks e as molduras das regiões em qualquer zoom.
world_layers-in-chunks = O número à direita: em quantos chunks eles estão.
world_layers-closer = Aproxime o mapa para ver
world_layers-legend-little = Pouco
world_layers-legend-much = Muito
world_layers-legend-nobody = Ninguém ficou aqui
world_layers-age-nobody = Ninguém ficou por aqui ainda.
world_layers-legend-edge = Chunks inacabados
world_layers-recent =
    { $days ->
        [7] Só onde alguém esteve na última semana
        [30] Só onde alguém esteve no último mês
        [90] Só onde alguém esteve nos últimos 3 meses
        [180] Só onde alguém esteve nos últimos seis meses
        [365] Só onde alguém esteve no último ano
       *[all] Todos os lugares onde alguém esteve
    }
    .tip = Arraste para a esquerda para ver só os lugares recentes. O resto fica cinza.
world_layers-biome-line = { $name }: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_layers-biome-more = E mais { $n } { $n ->
        [one] bioma
       *[other] biomas
    }
world_layers-biome-less = Mostrar menos
world_layers-picture = Salvar o mapa como imagem (F2)
    .tip = O mapa inteiro desta dimensão, nas cores escolhidas agora, como imagem em “Downloads”.
world_layers-picture-saving = Salvando a imagem…
world_layers-picture-saved = A imagem está em “Downloads”: { $file }
world_layers-picture-none = Ainda não há nada para salvar aqui.
world_layers-picture-failed = Não foi possível salvar a imagem: { $error }
world_layers-bare = Esconder tudo sobre o mapa (F1)
    .tip = Como o F1 no jogo: tudo sobre o mapa some e fica só o mapa. Para voltar: F1, Esc ou o botão no canto do mapa.

## Under the pointer
world_layers-spawner = Gerador de criaturas, altura { $y }
world_layers-group = { $name } e mais { $n } { $n ->
        [one] estrutura
       *[other] estruturas
    }
world_layers-group-kind = { $name }: { $n }
world_layers-group-other = Outras: { $n }
world_layers-group-zoom = Clique para aproximar o mapa: cada uma terá o seu próprio ícone

world_layers-layer-traders = { world_things-group-traders }
    .tip = Aldeões que fazem trocas e mercadores ambulantes. Clique no ícone para ver as trocas.
world_layers-layer-pets = Criaturas com nome e bichos de estimação
    .tip = Criaturas com etiqueta e domesticadas
