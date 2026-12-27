# Texts of src/world_side.rs: the lists beside the map, a player's card, a chunk's card.

## The head and the tabs
world_side-no-land = Este mundo ainda não tem terreno: ninguém jogou nele.

## Players and marks
world_side-players = Jogadores
world_side-player-seen = Esteve no jogo { $when }
world_side-more = Mais
world_side-player-place = { $place } · x { $x }, z { $z }
world_side-player-go = Mostrar no mapa
world_side-player-things = Itens
    .tip = O que o jogador veste, carrega e guarda no Baú de Ender
world_side-player-less = Menos
world_side-player-mode = { $mode ->
        [0] Modo sobrevivência
        [1] Modo criativo
        [2] Modo aventura
        [3] Modo espectador
       *[other] Modo de jogo desconhecido
    }
world_side-player-played = Neste mundo: { $time }
world_side-player-went = Distância: { $km } km a pé, nadando, montado e voando
world_side-player-mined = Blocos minerados: { $n }, entre eles minério de diamante: { $diamonds }
world_side-player-fights = Criaturas derrotadas: { $kills }, mortes: { $deaths }
world_side-player-level = Nível de experiência: { $n }
world_side-marks = Marcadores

## What does not appear in a world by itself
# The title over the chests players opened: not worth keeping, but signs they were there.
world_side-traces = Rastros de jogadores
# $n: in how many chunks. The chests players opened: not worth keeping, but kept.
world_side-opened-line = Baús abertos: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
    .text = Baús e barris que alguém abriu. Não é algo valioso, mas um sinal de que jogadores passaram por aqui: o jogo coloca os baús fechados. Aparar os mantém enquanto “{ world_trim-opened }” estiver marcado.

## The chunk clicked on the map
world_side-chunk = Chunk { $x }, { $z }
world_side-chunk-blocks = Blocos de { $x0 }, { $z0 } a { $x1 }, { $z1 }
world_side-chunk-none = Não há chunk aqui: o jogo ainda não o criou
world_side-chunk-later = Este lugar ainda está sendo lido
world_side-chunk-spawners = Geradores de criaturas: { $n }
world_side-chunk-opened = Baú ou barril aberto — um rastro de jogadores
# A colour square before a line: a click shows the map in those colours. $colors: their name in the layers'
# panel («Где были игроки»).
world_side-chunk-paint = Colorir o mapa: “{ $colors }”
world_side-chunk-copy = Copiar coordenadas
    .short = Copiar
    .tip = As coordenadas do meio deste chunk: x e z. Cole onde quiser ({ $keys }).
# $x, $z: the coordinates copied.
world_side-chunk-copied = Copiado: { $x } { $z }

## Structures
world_side-structures = Estruturas

world_side-traders-chips = Escolha uma profissão: os comerciantes dela aparecem na lista e no mapa
