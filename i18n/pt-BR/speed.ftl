# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Mods de velocidade, uma distância de renderização que o computador aguenta e memória para o jogo.
speed-home = O jogo está lento? Eu digo quais mods deixam ele mais rápido e o que mudar.
    .button = Acelerar o jogo

## The screen
speed-title = O jogo está lento?
speed-about = O que ajuda o jogo a rodar mais rápido: mods de velocidade, o que atrapalha, até onde ele desenha o mundo e quanta memória ele tem.

speed-trouble = O que atrapalha
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine e { $with } não funcionam juntos: o jogo pode não abrir ou ficar ainda mais lento. Melhor ficar com { $with }.
    .button = Desativar OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } e { $second } fazem a mesma coisa e atrapalham um ao outro. Basta um.
    .button = Desativar { $second }
# $name: the shader pack.
speed-shaders = Os shaders “{ $name }” estão ativados. Ficam bonitos, mas são o mais pesado para a placa de vídeo. Se o jogo está lento, tente sem eles.
    .button = Desativar shaders

speed-mods = Mods de velocidade
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Só mods conhecidos.
       *[other] Só mods conhecidos que milhões de jogadores usam.
    } Conferido no Modrinth: existem para { $game }.
speed-asking = Vendo no Modrinth o que existe para { $game }…
speed-no-loader = Mods são instalados junto com um carregador de mods: Fabric, NeoForge ou outro. Esta versão do jogo não tem nenhum.
speed-offline = Não foi possível perguntar ao Modrinth. Confira a internet.
    .button = Tentar de novo
speed-all-set = Tudo o que importa para a velocidade já está aqui.
# $names: the mods for speed that are here.
speed-already = Já instalados: { $names }
speed-install = Instalar
    .tip = Eu baixo do Modrinth com tudo de que ele precisa. Dá para tirar em “{ history-title }”.
speed-turn-on = Ativar
    .tip = Ele já está aqui, só desativado. Eu ativo.
# $n: how many mods.
speed-install-all = Instalar todos: { $n }
    .tip = Eu baixo do Modrinth com tudo de que eles precisam. Um botão em “{ history-title }” deixa tudo como estava.

# What each mod does.
speed-mod-sodium = Desenha o mundo muito mais rápido. Costuma dar mais quadros por segundo que qualquer outro.
speed-mod-embeddium = Desenha o mundo muito mais rápido. É o Sodium para Forge e NeoForge.
speed-mod-lithium = Acelera o próprio mundo: criaturas, mecanismos, física. Nada muda no jogo.
speed-mod-canary = Acelera o próprio mundo: criaturas, mecanismos, física. É o Lithium para Forge.
speed-mod-ferritecore = O jogo precisa de menos memória.
speed-mod-modernfix = O jogo abre mais rápido e usa menos memória.
speed-mod-immediatelyfast = Desenha mais rápido textos, ícones e itens na tela e nos menus.
speed-mod-entityculling = Não desenha criaturas e baús escondidos atrás das paredes.
speed-mod-moreculling = Não desenha lados de blocos que não aparecem de qualquer jeito, como dentro das folhas.
speed-mod-dynamicfps = Quando o jogo está minimizado ou você está em outra janela, ele quase não pesa no computador.
speed-mod-badoptimizations = Tira trabalho à toa com o céu, a luz e os mapas na mão.
speed-mod-c2me = Cria e carrega mais rápido as partes novas do mundo.
speed-mod-scalablelux = Calcula a luz mais rápido, então o mundo carrega antes.
speed-mod-slipstream = Mostra mais rápido na tela do Mac os quadros já desenhados.
speed-mod-gla = Dá ao jogo o OpenGL 4.6 no lugar do antigo 4.1 da Apple: shaders complexos e mods como o Voxy precisam dele. Parte do código é fechada: o autor não a publica.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Distância de renderização
# $render, $sim: chunks now.
speed-distance-now = Agora: renderização { $render } { $render ->
        [one] chunk
       *[other] chunks
    }, simulação { $sim } { $sim ->
        [one] chunk
       *[other] chunks
    }
speed-distance-about = A renderização é até onde você vê o mundo. A simulação é até onde, ao seu redor, o mundo vive: plantas crescem, criaturas andam. Quanto menos, mais leve para o computador.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = O computador tem { $gb } GB de memória. Ele aguenta renderização { $render } e simulação { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] A renderização já é menor, e o Modivi não vai aumentar.
       *[sim] A simulação já é menor, e o Modivi não vai aumentar.
    }
speed-distance-ok = Na medida certa para um computador com { $gb } GB de memória.
speed-distance-set = Colocar { $render } e { $sim }
    .tip = A névoa fica mais perto e o jogo roda mais rápido. Dá para desfazer em “{ history-title }”.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Quando falta memória, o jogo dá travadas ou fecha sozinho: nesse caso, dê mais a ele. Se já é suficiente, memória a mais não deixa o jogo mais rápido. { setup-memory-hint }
speed-no-file = O jogo ainda não tem configurações próprias. Abra-o uma vez e aqui dá para mudar a distância.
speed-next-start = O jogo usa as mudanças na próxima vez que abrir. Qualquer uma pode ser desfeita em “{ history-title }”.
