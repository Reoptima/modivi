study_view-name = Examinar
    .tip = Uma régua e um quadro: quantos blocos há entre dois lugares, o que há dentro do quadro, onde está o minério e o que cresce.
study_view-done = Concluído
    .tip = Fechar a régua e o quadro (Esc)
study_view-ruler = Régua
study_view-frame = Quadro
study_view-hint = { $mode ->
        [fly] Mire em um bloco e clique ou aperte Enter:
       *[orbit] Clique em um bloco, ou aponte para ele e aperte Enter:
    } { $what ->
        [ruler] { $step ->
            [second] esse é o segundo ponto da régua.
           *[first] esse é o primeiro ponto da régua.
        }
       *[frame] { $step ->
            [second] esse é o segundo canto do quadro.
           *[first] esse é o primeiro canto do quadro.
        }
    } { $mode ->
        [fly] Esc solta o mouse; outro Esc fecha.
       *[orbit] Esc fecha.
    }

study_view-said-point = Ponto: x { $x }, y { $y }, z { $z }
study_view-said-frame = Quadro de { $x } × { $y } × { $z }

study_view-straight-short = { $tenth ->
        [0] { $whole }
       *[other] { $whole },{ $tenth }
    }
study_view-point = Ponto { $n }: x { $x }, y { $y }, z { $z }
study_view-ruler-hint = Clique em dois blocos e a régua mostra a distância entre eles.
study_view-diff = Diferença
study_view-with-ends = Blocos com as pontas
study_view-along-x = Em x (leste–oeste)
study_view-along-y = Em y (altura)
study_view-along-z = Em z (sul–norte)
study_view-straight = Em linha reta: { $tenth ->
        [0] { $whole } { $whole ->
            [one] bloco
           *[other] blocos
        }
       *[other] { $whole },{ $tenth } blocos
    }
study_view-copy-points = Coordenadas
    .tip = Copiar as coordenadas dos dois pontos
study_view-go-second = Ir ao segundo ponto
    .tip = A vista 3D vai até o segundo ponto.
study_view-reset = Redefinir
study_view-copied = Copiado

study_view-frame-hint = Clique em dois blocos: eles são os cantos do quadro. Tudo o que está dentro é contado, até dentro da rocha.
study_view-frame-second = Agora clique no segundo canto.
study_view-size = { $x } × { $y } × { $z }, { $cells } { $cells ->
        [one] casa
       *[other] casas
    }
study_view-sides = Lados
    .tip = Mover cada lado do quadro um número exato de blocos
study_view-new = Novo quadro
    .tip = Tirar este quadro e colocar outro
study_view-edge = O quadro não pode ir além: ali acabam os blocos carregados. Mova a vista ou escolha uma área maior em “{ world_map-3d-looks }”.
study_view-reading = Contando o que há dentro…
study_view-west = Oeste
study_view-east = Leste
study_view-bottom = Embaixo
study_view-top = Em cima
study_view-north = Norte
study_view-south = Sul
study_view-less = { $side }: um bloco a menos
study_view-more = { $side }: um bloco a mais
study_view-handle = { $side }: arraste para mover este lado do quadro

study_view-tab-blocks = Blocos · { $n }
study_view-tab-things = Itens · { $n }
study_view-tab-ore = Minério · { $n }
study_view-tab-farm = Fazenda

study_view-row-read = { $name }: { $n }
study_view-row-read-more = { $name }: { $n } ({ $more })
study_view-stacks = { $rest ->
        [0] { $stacks } { $stacks ->
            [one] pilha
           *[other] pilhas
        }
       *[other] { $stacks } { $stacks ->
            [one] pilha
           *[other] pilhas
        } e { $rest }
    }
study_view-copy-list = Copiar como lista
    .tip = Copiar a lista para colar em anotações ou em um chat

study_view-total = Ao todo { $n } { $n ->
        [one] bloco
       *[other] blocos
    }: { $slots } { $slots ->
        [one] espaço
       *[other] espaços
    }{ $fits ->
        [1] , cabe no inventário.
       *[0] , são { $boxes } { $boxes ->
            [one] caixa de shulker
           *[other] caixas de shulker
        }.
    }
study_view-blocks-note = Contado como no jogo: uma porta ou uma cama é um item para duas casas, uma laje dupla são duas lajes. Ar, água e lava não contam.

study_view-holders = { $n } { $n ->
        [one] recipiente
       *[other] recipientes
    } no quadro
study_view-things-note = Com o que está dentro das caixas de shulker. Clique em um item e o quadro mostra onde ele está.

study_view-ore-range = Y { $from }…{ $to }
study_view-ore-most = mais em { $at }
study_view-ore-by-height = { $name } por altura
study_view-ore-deep = Em ardosiabissal: { $n }
study_view-ore-all = Mostrar todos os minérios
study_view-ore-note = Dentro do quadro só o minério aparece. Clique em um minério: só ele fica, e abaixo você vê em que alturas ele está.

study_view-mobs = Animais e criaturas
study_view-young = { $n ->
        [one] { $n } filhote
       *[other] { $n } filhotes
    }
study_view-crops = Plantações
study_view-ripe = { $n ->
        [one] { $n } maduro
       *[other] { $n } maduros
    }
study_view-farm-note = Maduro quer dizer pronto para colher.

study_view-saved = Tudo está como no último salvamento do mundo.
