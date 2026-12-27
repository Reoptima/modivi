# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Onde monstros podem nascer
    .tip = Lugares onde o jogo pode criar um monstro: chão adequado, dois blocos de altura e escuridão. A luz é a do último salvamento do mundo.
spawn_view-always = Sempre: é escuro até de dia
spawn_view-night = Só à noite e em tempestades
    .tip = Na superfície isso é quase todo o terreno. Desmarque e ficam as cavernas e os cantos escuros.
spawn_view-nether = Um monstro cabe aqui
spawn_view-end = Um enderman pode nascer aqui
spawn_view-nether-words = No Nether a luz quase não atrapalha. Piglins zumbificados, ghasts, cubos de magma, piglins e hoglins nascem também perto de lava e tochas. Esqueletos, esqueletos Wither e endermen, só onde a luz de blocos é 7 ou menos.
spawn_view-unknown-dim = O Modivi não conhece as regras desta dimensão: ela é mostrada como a Superfície.
spawn_view-peaceful = Neste mundo os monstros não nascem agora: dificuldade Pacífica. Está marcado onde nasceriam.
spawn_view-off = Neste mundo os monstros não nascem agora: as regras do jogo dizem isso. Está marcado onde nasceriam.
spawn_view-old = Um mundo de uma versão antiga do jogo: nela os monstros nasciam também com luz fraca de blocos, até 7.
spawn_view-saved-minutes = { $n ->
        [0] Luz como no salvamento do mundo agora mesmo
        [one] Luz como no salvamento do mundo há { $n } minuto
       *[other] Luz como no salvamento do mundo há { $n } minutos
    }
spawn_view-saved-hours = { $n ->
        [one] Luz como no salvamento do mundo há { $n } hora
       *[other] Luz como no salvamento do mundo há { $n } horas
    }
spawn_view-saved-days = { $n ->
        [one] Luz como no salvamento do mundo há { $n } dia
       *[other] Luz como no salvamento do mundo há { $n } dias
    }
spawn_view-game-open = O jogo está aberto: ele salva o mundo a cada 5 minutos.
    .server = O servidor está iniciado: ele salva o mundo a cada 5 minutos.
spawn_view-unlit = { $n ->
        [one] A luz não está calculada em { $n } [chunk](term-chunk): nada está marcado lá. O jogo a calcula quando alguém chega perto.
       *[other] A luz não está calculada em { $n } [chunks](term-chunk): nada está marcado lá. O jogo a calcula quando alguém chega perto.
    }
spawn_view-why = [Por que aqui não está marcado](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Monstros: sempre
spawn_view-here-night = Monstros: só à noite
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Aproxime o mapa para ver a camada.
spawn_view-fair-cut = No jogo limpo, a camada só aparece sem corte: um corte mostraria cavernas onde os jogadores ainda não estiveram.
