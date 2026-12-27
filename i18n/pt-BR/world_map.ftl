# Texts of src/world_map.rs: the map of a world and the controls over it.

## Under the pointer
world_map-here = x { $x }, z { $z }
# Along the map's bottom while the pointer is not over the map.
world_map-hint = Arraste o mapa com o mouse; a roda aproxima e afasta. Clique num lugar para ver o que há lá.
# The scale's line: $n blocks.
world_map-scale = { $n } { $n ->
        [one] bloco
       *[other] blocos
    }

## The controls over the map
# Opens the panel of the map's colours and of what the map shows over them.
world_map-layers = Camadas
    .tip = As cores do mapa e o que mostrar nele
# Fair play (`world/fair.rs`): its switch by «Слои»; the tip says what it does, on and off.
world_map-fair = Jogo limpo
    .on = O mapa como na sobrevivência: a terra que os jogadores puderam ver e as estruturas de que se aproximaram. O resto fica na névoa; sem subterrâneo nem geradores, e corte só no Nether. Clique para mostrar tudo.
    .off = Mostrar o mapa como na sobrevivência: névoa onde os jogadores não puderam ver, sem subterrâneo, sem geradores nem estruturas de que não se aproximaram.
# Under the pointer, over land in fair play's fog.
world_map-fog = Na névoa: os jogadores nunca viram tão longe
world_map-bare-back = Mostrar tudo de novo no mapa (F1 ou Esc)
# Bottom right of the map and the 3D view: shows or hides the buttons that move (arrows, turning, nearer...), the choice
# kept. Read by a screen reader as its name, the tip after it.
world_map-moves = Botões de movimento
    .tip = Setas, girar, subir e descer, aproximar e afastar com botões, para quem tem dificuldade com o mouse ou o teclado. O mouse e as teclas funcionam também sem eles.
# Bottom left of the map and the 3D view, before the hint: shows or hides the hint, the choice kept.
world_map-hints = Dica
    .tip = Mostrar ou esconder a dica embaixo
# F3's lines by the pointer: in English in every language, as the game's own debug screen has them.
world_map-f3-place = XZ: { $x } / { $z }
# $rx, $rz: the region file of the chunk.
world_map-f3-chunk = Chunk: { $x } { $z } in r.{ $rx }.{ $rz }.mca
# $id: the biome's id, as the game names it (minecraft:plains).
world_map-f3-biome = Biome: { $id }
# Opens the lists of what is in the world (a plate over the map, at its top right); the choice is kept.
world_map-lists = Listas
    .tip = Jogadores, marcadores, estruturas, coisas valiosas e rastros de jogadores
# For a screen reader: the map's name, and what is said after it.
world_map-map = Mapa do mundo
    .tip = As setas movem o mapa, mais e menos aproximam e afastam, Home vai até o jogador, M abre a vista em 3D. Tudo o que está no mapa também está em “{ world_map-lists }”.
# Instead of the map, for a world without land the map can read: none saved at all, or only the region files of
# the games before 1.2 (`.mcr`).
world_map-empty = Este mundo não tem terreno salvo — o mapa não tem nada para mostrar.
    .old = O terreno deste mundo está salvo no formato de versões muito antigas do jogo (antes da 1.2) — o Modivi não consegue desenhá-lo.
# Square buttons at the map's corner: their words show on hovering. The key in brackets does the same.
world_map-to-player = Ir até o jogador (Home)
    .none = Não há jogadores nesta dimensão
world_map-whole = O mundo inteiro
world_map-nearer = Aproximar (+)
world_map-farther = Afastar (-)
# The arrows over «К игроку»: they move the map as dragging it does.
world_map-left = Mover o mapa para a esquerda (seta para a esquerda)
world_map-up = Mover o mapa para cima (seta para cima)
world_map-down = Mover o mapa para baixo (seta para baixo)
world_map-right = Mover o mapa para a direita (seta para a direita)

## The height: the land's top, or a cut lower down (a slider, up is higher)
world_map-height = Altura
world_map-height-top = Superfície
    .tip = O terreno visto de cima, como do céu.
world_map-height-whole = Inteiro
    .tip = O Nether inteiro, sem corte.
world_map-height-slice = Corte
    .tip = Mostra o que está abaixo desta altura, como o minimapa do Xaero nas cavernas.
# $y: the height, as the game's F3 screen says it.
world_map-height-y = Y { $y }

## The map in 3D, a pilot (`world/solid_view.rs`): a square of chunks around the chunk picked, drawn in blocks
# The square button over the map that opens it; in 3D the same button goes back. "3D" is the sign on the button.
world_map-3d = 3D
    .tip = Vista em 3D (M): a área em volta do chunk escolhido (teste)
    .back = Voltar ao mapa (M ou Esc)
# For a screen reader: the view's name, and what is said after it.
world_map-3d-view = Parte do mundo em 3D
    .tip = As setas e W A S D movem, Q e E giram, R e F inclinam, mais e menos aproximam e afastam, C olha mais de perto, M ou Esc volta ao mapa.
# Along the view's bottom.
world_map-3d-hint = Arraste para mover e, com o botão direito, para girar; a roda aproxima e afasta. C olha mais de perto, M volta ao mapa.
world_map-3d-making = Montando a área…
world_map-3d-empty = Não há terreno salvo aqui — nada para mostrar.
world_map-3d-unsupported = A placa de vídeo deste computador não consegue mostrar a vista em 3D.
# The square's size: $n chunks along each side.
world_map-3d-side = { $n } × { $n }
    .tip = Mostrar uma área de { $n } × { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
# Buttons in 3D: their words show on hovering. The key in brackets does the same.
world_map-3d-left = Girar para a esquerda (Q)
world_map-3d-right = Girar para a direita (E)
world_map-3d-up = Ver de cima (R)
world_map-3d-down = Ver de lado (F)
world_map-3d-move-left = Mover para a esquerda (seta para a esquerda ou A)
world_map-3d-move-ahead = Mover para a frente (seta para cima ou W)
world_map-3d-move-back = Mover para trás (seta para baixo ou S)
world_map-3d-move-right = Mover para a direita (seta para a direita ou D)
# How far the far land shows in 3D ($n: blocks from the middle each way), three chips.
world_map-3d-reach = Distância
    .tip = O terreno em volta aparece até uns { $n } { $n ->
        [one] bloco
       *[other] blocos
    } para cada lado. Quanto mais perto, mais leve para a placa de vídeo.
world_map-3d-reach-near = Perto
world_map-3d-reach-middle = Média
world_map-3d-reach-far = Longe
# How the camera moves in 3D (chips over the view): around a point, or flying itself as in the game's spectator mode.
world_map-3d-orbit = Órbita
    .tip = A câmera gira em volta do ponto para onde olha
world_map-3d-fly = Voar
    .tip = Voe você mesmo, como um espectador no jogo: W A S D, Espaço sobe, Shift desce
# A tick while flying: off, one walks.
world_map-3d-through = Atravessar blocos
    .tip = Desmarque (ou aperte N) para voar como no Criativo: as paredes te param, Espaço duas vezes para descer ou decolar.
# How the land is shown in 3D, in the layers' panel: less for the computer to do, as usual, all there is; one by one.
world_map-3d-looks = Vista 3D
    .tip = O céu e a hora do dia, gráficos bonitos, o que mostrar e a qualidade.
world_map-3d-sky = Céu
world_map-3d-show = Mostrar
world_map-3d-quality = Qualidade
world_map-3d-own = Personalizada
world_map-3d-parts = Área e distância
world_map-3d-light-fancy = Com os gráficos bonitos a luz fica sempre ativada.
world_map-3d-hour-strip = Arraste o sol: a hora do dia. As setas mudam um quarto de hora.
world_map-3d-saving = Economia
    .tip = Menos memória e menos trabalho para a placa de vídeo: uma área de 8 × 8, só o terreno próximo.
world_map-3d-usual = Normal
    .tip = Uma área de 16 × 16, todo o terreno distante, a parte próxima dele em blocos.
world_map-3d-full = Completa
    .tip = Como “Normal”, e o terreno em blocos aparece muito mais longe.
world_map-3d-size = Área
world_map-3d-fine = Terreno distante
    .tip = Blocos reais com texturas e árvores até { $n } blocos ao redor (0: só cor e altura)
world_map-3d-fine-plain = Simples
world_map-3d-fine-blocks = De blocos
world_map-3d-fine-all = De blocos, mais longe
world_map-3d-things = Criaturas e itens
    .tip = Animais, monstros, aldeões, suportes, molduras, pinturas e itens no chão, onde o jogo os salvou.
world_map-3d-roof = Teto do Nether
    .tip = A camada de rocha matriz sobre todo o Nether e o que estiver em cima dela. Sem o teto, dá para ver de cima as cavernas embaixo.
world_map-3d-thing-baby = Filhote
world_map-3d-thing-tame = Domesticado
world_map-3d-thing-health = Vida: { $n }
world_map-3d-thing-wears = Veste: { $list }
world_map-3d-thing-inside = Dentro: { $list }
world_map-3d-hour = Hora do dia
    .tip = Só nesta vista: nada muda no mundo.
world_map-3d-hour-plain = Sempre claro
world_map-3d-hour-world = Como no mundo
world_map-3d-hour-dawn = Amanhecer
world_map-3d-hour-noon = Dia
world_map-3d-hour-dusk = Pôr do sol
world_map-3d-hour-night = Noite
world_map-3d-fancy = Gráficos bonitos
    .tip = Sombras do sol, luz suave, ondas e reflexos, nuvens, clima. A placa de vídeo trabalha muito mais e o Modivi ocupa mais memória.
world_map-3d-fancy-none = A placa de vídeo deste computador não consegue mostrar os gráficos bonitos.
world_map-3d-weather-clear = Limpo
world_map-3d-weather-cloudy = Nublado
world_map-3d-weather-rain = Chuva
world_map-3d-weather-snow = Neve
world_map-3d-shoot = Imagem da vista sem os botões, em Downloads (F2)
world_map-3d-light = Luz como no jogo
    .tip = Tochas, lava e janelas iluminam como está salvo no mundo. As cavernas nunca ficam totalmente escuras.
world_map-3d-moving = Água, fogo, folhas e grama se movem
    .tip = Enquanto está ativado, a placa de vídeo trabalha o tempo todo.
# What is in a container, or with a player: how to open it; what its slots are; a thing with how many.
world_map-3d-chest-click = Clique para ver o que tem dentro
world_map-3d-chest-right = Clique com o botão direito para ver o que tem dentro
world_map-3d-chest-player-click = Clique para ver o que carrega
world_map-3d-chest-player-right = Clique com o botão direito para ver o que carrega
world_map-3d-chest-none = Não há nada para abrir aqui.
world_map-3d-chest-player = Jogador
world_map-3d-chest-worn = Vestido
world_map-3d-chest-hand = Mão secundária
world_map-3d-chest-carried = Inventário
world_map-3d-chest-ender = Baú de Ender
world_map-3d-chest-ender-of = Baú de Ender: { $who }
world_map-3d-chest-more = Mãos e o resto
world_map-3d-chest-taken = { $n } de { $all } ocupados
world_map-3d-chest-hint = Quadradinhos no canto mostram que há algo dentro. Clique para abrir; Esc volta.
world_map-3d-chest-free = { $name }: vazio
world_map-3d-chest-look = { $name } (só aparência)
world_map-3d-chest-place = { $place ->
    [head] Cabeça
    [chest] Corpo
    [legs] Pernas
    [feet] Pés
   *[hand] Mão secundária
}
world_map-3d-chest-many = { $name } ×{ $n }
world_map-3d-durability = Durabilidade: { $left } de { $all }
# A sign's name and how far it is ($n blocks).
world_map-3d-away = { $name }, { $n } { $n ->
        [one] bloco
       *[other] blocos
    }
world_map-3d-north = Olhar para o norte
world_map-3d-surface = Para a superfície
# Where one is in 3D and which way one looks ($way: north, east, south or west).
world_map-3d-place =
    x { $x }, y { $y }, z { $z }, olhando para o { $way ->
        [north] norte
        [east] leste
        [south] sul
       *[west] oeste
    }
# The same while flying, with how fast: $speed blocks a second (it was in the flight's hint).
world_map-3d-place-fly =
    x { $x }, y { $y }, z { $z }, olhando para o { $way ->
        [north] norte
        [east] leste
        [south] sul
       *[west] oeste
    }, { $speed } { $speed ->
        [one] bloco
       *[other] blocos
    } por segundo
# Buttons while flying.
world_map-3d-rise = Subir (Espaço)
world_map-3d-sink = Descer (Shift)
world_map-3d-faster = Mais rápido (mais ou a roda)
world_map-3d-slower = Mais devagar (menos ou a roda)
# Along the view's bottom while flying and walking (how fast is in the place line: world_map-3d-place-fly).
world_map-3d-fly-hint =
    Clique na vista para olhar em volta com o mouse, Esc solta. W A S D para voar, Espaço e Shift sobem e descem, Ctrl vai mais rápido, a roda muda a velocidade, C olha mais de perto, M volta ao mapa. { $mode ->
        [through] N para voar entre os blocos, como no Criativo.
       *[soars] Espaço duas vezes para andar, N para atravessar blocos.
    }
world_map-3d-walk-hint = Clique na vista para olhar em volta com o mouse, Esc solta. W A S D para andar, Espaço para pular, Ctrl para correr, Shift para agachar, C para olhar mais de perto, M para voltar ao mapa. Espaço duas vezes para voar, N para atravessar blocos.
# The card of a block pointed at in 3D: its place; whose respawn point a bed is ($who: the player's name); a
# container never opened (a structure's chest), or empty; more kinds of things than shown ($n).
world_map-3d-ripe = Maduro
world_map-3d-grown = { $n }% crescido
world_map-3d-power = Sinal: { $n } de 15
world_map-3d-honey = Mel: { $n } de { $all }
world_map-3d-zoom = Olhar mais de perto (segure C, roda para mais)
world_map-3d-gate-none = Ninguém esteve ainda onde este portal leva: { $place }.
world_map-3d-gate-click = Clique para atravessar o portal
world_map-3d-gate-right = Voe para dentro ou clique com o botão direito para atravessar
world_map-3d-live = O mundo está aberto no jogo: a vista se atualiza quando o jogo salva.
    .server = O servidor está iniciado: a vista se atualiza quando ele salva o mundo.
world_map-3d-at = x { $x }, y { $y }, z { $z }
world_map-3d-respawn = { $who } renasce aqui
world_map-3d-respawn-someone = O ponto de renascimento de alguém (o nome do jogador é desconhecido)
world_map-3d-loot = Ninguém abriu ainda: o jogo coloca o saque quando for aberto.
world_map-3d-empty-inside = Vazio por dentro
world_map-3d-more = …e mais { $n }
# Under the hint in 3D, what the square cost: its chunks read, its faces, its textures, what it takes on the graphics card
# ($size: "3,1 МБ"), how long it took to make ($ms).
world_map-3d-cost = { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    }, { $faces } { $faces ->
        [one] face
       *[other] faces
    }, { $pictures } { $pictures ->
        [one] textura
       *[other] texturas
    }, { $size } na placa de vídeo, montado em { $ms } ms

world_map-3d-trader-right = Clique com o botão direito para ver as trocas
