# Texts of src/world_portal.rs: the Nether portals and their pairs.

## The layers' panel
# The number beside it (drawn by the panel): how many portals the dimension shown has.
world_portal-layer = Portais
    .tip = Portais para o Nether e de volta. O número à direita é quantos existem. Clique num portal no mapa para ver aonde ele leva.

## A portal on the map and in a chunk's card
# $to: where the portal leads: nether, overworld, other (a portal in a dimension of a mod).
world_portal-to = { $to ->
        [nether] Portal para o Nether
        [overworld] Portal para a Superfície
       *[other] Portal do Nether
    }
world_portal-looking = Vendo aonde o portal leva…
# $x, $z: the block the portal leads to. $to: nether, overworld.
world_portal-pair = { $to ->
        [nether] O par no Nether: perto de x { $x }, z { $z }
       *[overworld] O par na Superfície: perto de x { $x }, z { $z }
    }
# $x, $z: the portal the game takes there.
world_portal-found = Já existe um portal lá: x { $x }, z { $z }. O jogo vai levar você até ele
world_portal-none = Não há portal por perto: o jogo vai construir um novo
# Nobody has been in the other dimension yet. $x, $z: where the game will build the pair.
world_portal-no-dim = { $to ->
        [nether] Ninguém foi ao Nether ainda. Quando você entrar neste portal, o jogo vai construir o par perto de x { $x }, z { $z }
       *[overworld] Ninguém foi à Superfície ainda. Quando você entrar neste portal, o jogo vai construir o par perto de x { $x }, z { $z }
    }
world_portal-show = Mostrar
    .tip = { $to ->
        [nether] Abrir o Nether neste lugar
       *[overworld] Abrir a Superfície neste lugar
    }
# A chunk without a portal: the same place in the other dimension.
world_portal-place = { $to ->
        [nether] No Nether, este lugar fica perto de x { $x }, z { $z }
       *[overworld] Na Superfície, este lugar fica perto de x { $x }, z { $z }
    }

## The pair shown on the map («Показать»)
# $from: where the portal is: overworld, nether.
world_portal-here = { $from ->
        [overworld] Um portal da Superfície leva até aqui
       *[nether] Um portal do Nether leva até aqui
    }
# $n: blocks each way (16 in the Nether, 128 in the Overworld).
world_portal-search = Aqui o jogo procura um portal: { $n } { $n ->
        [one] bloco
       *[other] blocos
    } para cada lado
world_portal-taken = O jogo vai levar você até este portal

## More of a portal in a chunk's card
world_portal-gone = Não há mais portal aqui: ele foi quebrado depois que o Modivi leu o mapa.
world_portal-one = Portal em x { $x }, y { $y }, z { $z }
world_portal-unseen = O jogo não vê este portal: ele não está nos registros do mundo. Isso acontece quando o mundo foi editado por programas. Apague e acenda de novo, e o jogo vai vê-lo.
world_portal-either = Há dois portais igualmente perto lá: o jogo vai pegar qualquer um deles
world_portal-depends = Depende de onde você fica no portal:
world_portal-way = { $end ->
        [west] na borda oeste:
        [east] na borda leste:
        [north] na borda norte:
        [south] na borda sul:
       *[some] em uma parte:
    } { $what ->
        [place] para o portal do lugar
        [own] para o seu portal novo
        [portal] para o portal em x { $x }, y { $y }, z { $z }
        [either] para um de dois portais igualmente perto em x { $x }, y { $y }, z { $z }
       *[new] o jogo vai construir um novo em x { $x }, z { $z }
    }
world_portal-mine = Vou quebrar
world_portal-mine-place = Seu portal
world_portal-mine-new = Seu portal novo

## «Где строить портал», the planner
world_portal-plan = Onde construir um portal
    .tip = Mostra onde construir um portal para que ele leve de ida e de volta, como um par
world_portal-plan-off = Os portais do Nether só levam entre a Superfície e o Nether: o Modivi não calcula o End nem as dimensões de mods
world_portal-done = Pronto
    .tip = Fechar “{ world_portal-plan }” (Esc)
world_portal-at = { $side ->
        [nether] Portal no Nether
       *[overworld] Portal na Superfície
    }
world_portal-field = { $of ->
        [own] Seu portal novo, { $k }
       *[place] Lugar, { $k }
    }
world_portal-field-y = A altura dos seus pés no portal (a fileira de baixo da abertura), como o Y na tela F3
world_portal-copy = Copiar
world_portal-copied = Copiado
world_portal-copy-named = { $button }: x { $x }, y { $y }, z { $z }
world_portal-pick = Ou escolha um portal
world_portal-pick-row = x { $x }, z { $z }: { $n } { $n ->
        [one] bloco
       *[other] blocos
    }
world_portal-ready = Portal pronto { $w } × { $h }, ao longo de { $axis }
world_portal-road = { $side ->
        [nether] { $from ->
            [player] Do jogador: { $nether } { $nether ->
                [one] bloco
               *[other] blocos
            } pelo Nether; na Superfície isso dá { $walk }
           *[spawn] Do ponto de nascimento: { $nether } { $nether ->
                [one] bloco
               *[other] blocos
            } pelo Nether; na Superfície isso dá { $walk }
        }
       *[overworld] { $from ->
            [player] Do jogador: { $walk } { $walk ->
                [one] bloco
               *[other] blocos
            } a pé ou cerca de { $nether } pelo Nether
           *[spawn] Do ponto de nascimento: { $walk } { $walk ->
                [one] bloco
               *[other] blocos
            } a pé ou cerca de { $nether } pelo Nether
        }
    }
world_portal-there-side = { $side ->
        [nether] No Nether
       *[overworld] Na Superfície
    }
world_portal-build = Construa o portal aqui: x { $x }, y { $y }, z { $z }
world_portal-square = [Onde o jogo procura](term-portal-search): um quadrado de { $n } × { $n } ao redor deste ponto, em qualquer altura
world_portal-empty = Não há portais aqui: o jogo vai construir um novo ao lado do ponto
world_portal-row = Portal em x { $x }, y { $y }, z { $z }: a { $n } { $n ->
        [one] bloco
       *[other] blocos
    } { $to ->
        [place] do lugar
       *[point] do ponto
    }{ $taken ->
        [yes] , o jogo vai pegá-lo
       *[no] {""}
    }
world_portal-break = Vou quebrar
    .tip = Calcula como se este portal não existisse e explica como tirá-lo
world_portal-own = Vou construir o meu aqui
    .tip = Adiciona ao plano um portal novo de 2 × 3 numa moldura de 4 × 5 neste ponto. Mova-o pelos campos ou com “{ world_portal-own-elsewhere }”.
world_portal-along = Ao longo de { $axis }
world_portal-floor-fair = Ninguém esteve lá ainda: no jogo limpo, o Modivi não mostra que chão há lá
world_portal-floor-here = Está no chão: Y { $y }
world_portal-floor = Chão perto: Y { $y }, { $n } { $way ->
        [higher] acima
       *[lower] abaixo
    } do ponto
world_portal-floor-set = Pôr no chão
world_portal-floor-none = Não há chão perto do ponto
world_portal-lava = Há lava embaixo deste lugar
world_portal-show-there = { $side ->
        [nether] Mostrar no Nether
       *[overworld] Mostrar na Superfície
    }
world_portal-show-place = Mostrar o lugar
world_portal-failed = Não deu para ler o mundo: vou tentar de novo
world_portal-to-there = Ida: { $what ->
        [place] para o portal do lugar
        [own] para o seu portal novo
        [portal] para o portal em x { $x }, y { $y }, z { $z }
        [either] para um de dois portais igualmente perto em x { $x }, y { $y }, z { $z }
       *[new] o jogo vai construir um novo em x { $x }, z { $z }
    }
world_portal-to-there-depends = Ida: depende de onde você fica no portal
world_portal-back-from = Do portal em x { $x }, y { $y }, z { $z }:
world_portal-back = Volta: { $what ->
        [place] aqui mesmo, o par combina
        [own] para o seu portal novo: é um [portal de mão única](term-portal-one-way)
        [portal] para o portal em x { $x }, y { $y }, z { $z }: é um [portal de mão única](term-portal-one-way)
        [either] para um de dois portais igualmente perto em x { $x }, y { $y }, z { $z }: pode ser um [portal de mão única](term-portal-one-way)
       *[new] o jogo vai construir um novo em x { $x }, z { $z }: é um [portal de mão única](term-portal-one-way)
    }
world_portal-back-depends = Volta: depende de onde você fica no portal
world_portal-pair-ok = O par combina
world_portal-fix-build = Para o par combinar, construa seu portal exatamente em x { $x }, y { $y }, z { $z }
world_portal-fix-break = Para o par combinar, quebre o portal { $side ->
        [nether] do Nether
       *[overworld] da Superfície
    } em x { $x }, y { $y }, z { $z }
world_portal-fix-none = Um passo só não forma um par: tente outro lugar ou quebre portais próximos
world_portal-changes = O que mais muda:
world_portal-change = { $side ->
        [nether] O portal do Nether
       *[overworld] O portal da Superfície
    } em x { $x }, z { $z } vai levar { $will ->
        [place] para o portal do lugar
        [own] para o seu portal novo
        [portal] para o portal em x { $wx }, z { $wz }
        [new] para um portal novo que o jogo vai construir
       *[some] para lugares diferentes, conforme onde você fica
    }, e não { $was ->
        [place] para o portal do lugar
        [own] para o seu portal novo
        [portal] para o portal em x { $ox }, z { $oz }
        [new] para um portal novo que o jogo construiria
       *[some] para lugares diferentes
    }
world_portal-note = Quebrar o portal { $side ->
        [nether] do Nether
       *[overworld] da Superfície
    } em x { $x }, y { $y }, z { $z }
world_portal-note-way = { $how ->
        [portal] Agora o portal em x { $px }, z { $pz } leva até ele
        [here] A { $n } { $n ->
            [one] bloco
           *[other] blocos
        } do lugar
       *[near] A { $n } { $n ->
            [one] bloco
           *[other] blocos
        } do ponto aonde seu portal vai levar
    }
world_portal-note-take = Leve uma pederneira ou uma bola de fogo e 10 blocos de obsidiana. Se você quebrar o portal do outro lado, não haverá volta até acender um novo.
world_portal-note-pick = O mais rápido para quebrar a moldura é uma picareta de diamante ou de netherita: cerca de 9 segundos por bloco; com uma picareta de ferro, cerca de 40 segundos, e com a mão, cerca de 4 minutos. Quebre qualquer bloco da moldura, menos um canto.
world_portal-note-order = Primeiro construa e acenda seu portal, depois quebre este: assim sempre há caminho de volta.
world_portal-saved = Tudo está como no último salvamento do mundo. Só contam a Superfície e o Nether: o Modivi não calcula o End nem as dimensões de mods.
world_portal-live = O jogo está aberto: ele salva o mundo a cada 5 minutos e, no modo um jogador, também ao pausar (Esc). Um portal que você acabou de acender ou quebrar aparece no Modivi depois de salvar.

## «Дорога через Незер»: two places of the Overworld and the road between them through the Nether (route_view.rs)
world_portal-mode-one = Um portal
world_portal-mode-road = Caminho pelo Nether
    .tip = Dois lugares da Superfície e o caminho entre eles pelo Nether: onde construir os portais, quanto andar e para que lado
world_portal-route-end = { $n ->
        [1] De
       *[other] Para
    }
world_portal-route-at = { $built ->
        [yes] portal em x { $x }, y { $y }, z { $z }
       *[no] portal novo em x { $x }, y { $y }, z { $z }
    }
world_portal-route-details = Mais
    .tip = Abrir este lugar em “{ world_portal-mode-one }”: os portais perto, “{ world_portal-break }”, o chão, o que levar
world_portal-route-of = Lugar { $n } do caminho pelo Nether
world_portal-route-pair = { $how ->
        [ok] O par combina: no Nether, em x { $x }, y { $y }, z { $z }
        [own] O par combina: no Nether, seu portal novo em x { $x }, y { $y }, z { $z }
        [new] Ainda não há portal no Nether: o jogo vai construir um a até 16 blocos de x { $x }, y { $y }, z { $z }. Onde exatamente, não dá para saber antes
        [cross] O par não combina: no Nether o jogo vai levar ao portal do lugar { $other } em x { $x }, y { $y }, z { $z }
        [cross-back] O par não combina: na volta o jogo leva ao lugar { $other }
        [back] O par não combina: na volta o jogo leva ao portal em x { $x }, y { $y }, z { $z }: é um [portal de mão única](term-portal-one-way)
        [back-new] O par não combina: na volta o jogo constrói um portal novo em x { $x }, z { $z }: é um [portal de mão única](term-portal-one-way)
        [either] No Nether, um de dois portais igualmente perto em x { $x }, y { $y }, z { $z }: qual o jogo vai pegar, não dá para saber antes
       *[depends] Para onde o portal leva depende de onde você fica nele: veja “{ world_portal-route-details }”
    }
world_portal-route-passed = { $far ->
        [yes] O jogo não vai achar seu portal novo: ele está a mais de 16 blocos do ponto x { $x }, z { $z }
       *[no] O jogo não vai pegar seu portal novo: o portal em x { $x }, y { $y }, z { $z } está mais perto do ponto
    }
world_portal-route-cross = As pontas vão se misturar: os quadrados onde o jogo procura os portais dos lugares 1 e 2 no Nether se sobrepõem.
world_portal-route-fragile = Os quadrados de busca dos lugares 1 e 2 no Nether se sobrepõem. Enquanto o portal do lugar { $n } estiver no Nether, os pares combinam. Se você quebrá-lo, o lugar { $n } vai levar ao portal do lugar { $other }.
world_portal-route-edge = { $way ->
        [there] O ponto do lugar { $n } no Nether bate na borda do mundo: o jogo vai deixá-lo na borda.
       *[back] A volta do lugar { $n } bate na borda do mundo: o jogo vai deixar o ponto na borda, e o par pode não combinar.
    }
world_portal-route-title = O caminho no Nether
world_portal-route-straight = Em linha reta: { $n } { $n ->
        [one] bloco
       *[other] blocos
    } para o { $dir ->
        [n] norte
        [ne] nordeste
        [e] leste
        [se] sudeste
        [s] sul
        [sw] sudoeste
        [w] oeste
       *[nw] noroeste
    }
    .tip = Vire-se até o primeiro número da linha Facing na tela F3 ficar perto de { $yaw }. Na volta, perto de { $back }.
world_portal-route-height = { $way ->
        [up] Sobe { $n }
        [down] Desce { $n }
       *[flat] Plano
    }: os portais no Nether estão na altura { $a } e { $b }
world_portal-route-height-unknown = A altura do caminho só vai ser conhecida quando os portais do Nether existirem
world_portal-route-axes = Por x e z: { $n } { $n ->
        [one] bloco
       *[other] blocos
    }: para o { $xdir ->
        [e] leste
       *[w] oeste
    } até x { $x }, depois para o { $zdir ->
        [s] sul
       *[n] norte
    } até z { $z }
world_portal-route-compare = Pelo Nether é { $k } vezes mais curto: em linha reta pela Superfície são { $w } { $w ->
        [one] bloco
       *[other] blocos
    }
world_portal-route-compare-not = { $way ->
        [little] Pelo Nether é só um pouco mais curto
       *[not] Pelo Nether não é mais curto
    }: em linha reta pela Superfície são { $w } { $w ->
        [one] bloco
       *[other] blocos
    }
world_portal-route-run = Correndo: cerca de { $fast } { $fastm ->
        [yes] { $fast ->
            [one] minuto
           *[other] minutos
        }
       *[no] { $fast ->
            [one] segundo
           *[other] segundos
        }
    } em vez de { $slow } { $slowm ->
        [yes] { $slow ->
            [one] minuto
           *[other] minutos
        }
       *[no] { $slow ->
            [one] segundo
           *[other] segundos
        }
    }
world_portal-route-both = Para os dois pares combinarem com certeza, construa seus próprios portais no Nether exatamente nos pontos.
world_portal-route-build-both = Vou construir os dois
world_portal-route-over = { $n } { $n ->
        [one] bloco
       *[other] blocos
    } pela Superfície
world_portal-route-overlap = Os quadrados se sobrepõem
world_portal-route-ok = Os dois pares combinam
world_portal-route-bad = Lugar { $n }: o par não combina

## «Поставь …»
world_portal-put = { $what ->
        [point] { $n ->
            [1] Ponha o lugar 1: de onde você sai
           *[other] Ponha o lugar 2: para onde você vai
        }
        [point-again] { $n ->
            [1] Mude o lugar 1: de onde você sai
           *[other] Mude o lugar 2: para onde você vai
        }
        [place] Ponha o lugar do portal
        [place-again] Mude o lugar do portal
        [own] { $side ->
            [nether] Ponha seu próprio portal no Nether
           *[overworld] Ponha seu próprio portal na Superfície
        }
       *[point-own] Ponha seu próprio portal do lugar { $n } no Nether
    }
world_portal-put-how = { $how ->
        [map] Clique no mapa ou num portal.
        [keys] As setas movem o mapa; Enter põe na cruz do meio.
        [square] Clique dentro do quadrado: é lá que o jogo vai achá-lo.
        [block] Clique num bloco.
        [aim] Mire a cruz num bloco e clique, ou aperte Enter.
       *[catch] Clique na vista para olhar com o mouse. Depois mire a cruz num bloco e clique. Ou aperte Enter já: o bloco do meio.
    } { $esc ->
        [mouse] Esc solta o mouse.
        [again] Esc deixa como estava.
       *[off] Esc cancela.
    }
world_portal-put-elsewhere = { $what ->
        [point] Os lugares do caminho ficam na Superfície.
        [place] { $side ->
            [nether] Este lugar fica no Nether.
           *[overworld] Este lugar fica na Superfície.
        }
       *[own] { $side ->
            [nether] Seu próprio portal fica no Nether.
           *[overworld] Seu próprio portal fica na Superfície.
        }
    }
world_portal-put-here = { $at ->
        [portal] Aqui: o portal em x { $x }, y { $y }, z { $z }
        [gem] Aqui: o portal do chunk em x { $x }, z { $z }
        [solid] Aqui: { $name }, x { $x }, y { $y }, z { $z }
        [spot] Aqui: x { $x }, y { $y }, z { $z }
       *[block] Aqui: x { $x }, z { $z }
    }
world_portal-put-off = { $again ->
        [yes] Ficou como estava
       *[no] Nada foi colocado
    }
world_portal-again = Mudar
world_portal-put-start = Pôr
world_portal-player = Onde o jogador está
    .tip = Onde o jogador estava quando o mundo foi salvo pela última vez
world_portal-player-at = x { $x }, z { $z }
world_portal-by-coords = Por coordenadas
world_portal-typed = Coordenada { $k }
world_portal-own-elsewhere = Vou pôr em outro lugar
world_portal-own-at-point = No ponto x { $x }, z { $z }
world_portal-place-word = Lugar do portal
world_portal-route-state = { $state ->
        [put] pondo
        [again] mudando
        [wait] depois do lugar { $n }
       *[none] não colocado
    }
world_portal-route-later = O caminho aparece quando os dois lugares estiverem colocados.
world_portal-route-own = Seu próprio portal no Nether · pondo
world_portal-route-badge = { $n ->
        [1] Lugar 1, de onde você sai. Clique para mudar.
       *[other] Lugar 2, para onde você vai. Clique para mudar.
    }
world_portal-route-click = Para mudar um lugar: “{ world_portal-again }” no cartão, ou um clique no ícone dele no mapa. Os cartões dos chunks voltam quando você apertar “{ world_portal-done }”.
world_portal-click = Para mudar o lugar ou seu próprio portal, use os botões do cartão. Os cartões dos chunks voltam quando você apertar “{ world_portal-done }”.
