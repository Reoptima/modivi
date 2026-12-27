# Texts of src/world_trim.rs: trimming the land of a world.

## Under the pointer
world_trim-here-goes = Sai ao aparar
world_trim-here-picked = Sai: marcado à mão
world_trim-here-important = Sai: marcado à mão, mas aqui há algo importante
world_trim-here-pinned = Fica: fixado à mão
world_trim-here-guarded = Fica: há algo importante perto
world_trim-here-stays = { $n ->
        [0] Fica: nada sai pelo tempo
       *[other] Fica: os jogadores estiveram aqui mais de { $n } min
    }
world_trim-here-recent = Fica: alguém esteve aqui há pouco
world_trim-here-played = Fica: a até { $n } { $n ->
        [one] chunk
       *[other] chunks
    } de onde se jogou
world_trim-here-finished = Fica: o jogo terminou este lugar
world_trim-here-unreadable = Fica: não deu para ler

## The ways to trim
world_trim-ways = Como aparar
world_trim-way-gentle = Com cuidado
    .text = Só as bordas inacabadas do mundo, que o jogo começou e deixou.
world_trim-way-usual = Normal
    .text = Onde os jogadores estiveram menos de { $minutes } min, a mais de { $margin } { $margin ->
        [one] chunk
       *[other] chunks
    } de onde jogaram. Não mexe em { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } ao redor do que é importante.
world_trim-way-strong = Forte
    .text = Onde os jogadores estiveram menos de { $minutes } min. Não mexe em { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } ao redor do que é importante.
world_trim-way-stronger = Muito forte
    .text = Onde os jogadores estiveram menos de { $minutes } min. Não mexe em { $radius } { $radius ->
        [one] chunk
       *[other] chunks
    } ao redor do que é importante.
world_trim-way-own = Personalizado
    .text = Como está em “{ world_trim-tune }”.
world_trim-tune = Ajustar
world_trim-tune-edges = Em “{ world_trim-way-gentle }”, o tempo e a idade não contam: só saem as bordas inacabadas.

## A chunk's card on the trim's tab
world_trim-card-keep = { world_trim-tool-keep }
    .tip = Este chunk fica, digam o que disserem as regras
world_trim-card-cut = { world_trim-tool-cut }
    .tip = Este chunk sai, mesmo que as regras o deixem
world_trim-card-rules = Como as regras decidirem
    .tip = Sai ou fica, como as regras acima decidirem

## Trimming
world_trim-title = Aparar o terreno
    .text = Tira do mundo os lugares onde os jogadores quase não estiveram, e o mundo fica menor. Se alguém for lá depois, o jogo cria esses lugares de novo, como eram antes dos jogadores.
world_trim-time = { $n ->
        [0] Não tirar nada pelo tempo
       *[other] Tirar onde os jogadores estiveram menos de { $n } min
    }
world_trim-radius = Não mexer ao redor de jogadores, camas, marcadores e coisas valiosas: { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ({ $blocks } blocos)
    .tip = Um chunk é um pedaço do mundo de 16 × 16 blocos. Baús e barris protegem só o próprio chunk.
world_trim-margin = { $n ->
        [0] Sem margem ao redor de onde se jogou
       *[other] Ao redor de onde se jogou ficam { $n } { $n ->
            [one] chunk
           *[other] chunks
        }
    }
    .tip = Lugares onde os jogadores passaram pelo menos o tempo acima. A terra ao redor deles se vê de lá, e o jogo e os mods a criam de qualquer jeito ao redor do jogador. As bordas inacabadas saem aqui também.
world_trim-margin-from = { $who ->
        [mod] { $name } cria terreno até { $far } { $far ->
                [one] chunk
               *[other] chunks
            } ao redor do jogador.
        [lan] { $name } cria terreno até { $far } { $far ->
                [one] chunk
               *[other] chunks
            } ao redor do jogador quando o mundo é aberto com “Abrir em LAN” ou roda num servidor.
       *[game] O jogo cria terreno até { $far } { $far ->
                [one] chunk
               *[other] chunks
            } ao redor do jogador: é a configuração “Distância de renderização”.
    }
world_trim-opened = Manter baús abertos
    .tip = Lugares onde alguém só abriu um baú e foi embora. Desmarcado, eles também podem sair, e lá haverá baús fechados de novo.
world_trim-age = { $n ->
        [0] Tanto faz quando alguém esteve lá por último
        [7] E onde ninguém esteve há uma semana
        [30] E onde ninguém esteve há um mês
        [90] E onde ninguém esteve há três meses
        [180] E onde ninguém esteve há meio ano
        [365] E onde ninguém esteve há um ano
       *[other] E onde ninguém esteve há { $n } dias
    }
    .tip = Os lugares onde alguém esteve há pouco ficam, mesmo que tenha passado pouco tempo lá.
world_trim-all = Em todas as dimensões
    .tip = { world_trim-ask-all }
world_trim-hand = Marcar à mão
    .text = Escolha “{ world_trim-tool-keep }” ou “{ world_trim-tool-cut }” e passe o mouse pelo mapa. Ou clique num chunk e decida no cartão dele.
world_trim-tool-look = Olhar
world_trim-tool-keep = Manter
world_trim-tool-cut = Tirar
world_trim-tool-erase = Apagar marcas
world_trim-brush = Pincel:
world_trim-brush-frame = Moldura
    .tip = Arraste uma moldura ou clique em dois cantos. No teclado, pressione Enter em cada canto. As setas movem o centro em um chunk. Esc cancela o primeiro canto.
world_trim-hand-count = Fixados: { $keep }, tirar à mão: { $cut }
world_trim-hand-clear = Limpar as marcas
# «Отменить» and «Повторить» over the map on the trim's tab: the trim's choices (marks by hand, the way,
# «Настроить»), none of them written to the world yet. $step: one of world_trim-step-*.
world_trim-undo = Desfazer
    .tip = Desfazer: { $step }
    .none = Não há nada para desfazer.
world_trim-redo = Refazer
    .tip = Refazer: { $step }
    .none = Não há nada para refazer.
    .keys = { $redo } ou { $also }
world_trim-undone = Desfeito: { $step }
world_trim-redone = Refeito: { $step }
world_trim-undo-trimmed = O terreno já foi aparado no mundo: dá para desfazer em “{ history-title }”.
# A step; $n: the chunks it changed.
world_trim-step-keep = “{ world_trim-tool-keep }” em { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-cut = “{ world_trim-tool-cut }” em { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-erase = “{ world_trim-tool-erase }” em { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-rules = “{ world_trim-card-rules }” em { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-step-clear = “{ world_trim-hand-clear }”
world_trim-step-spare = “{ world_trim-spare }” em { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
# $way: the way's name (world_trim-way-*).
world_trim-step-way = “{ $way }”
world_trim-step-tune = uma mudança em “{ world_trim-tune }”
world_trim-key-stays = Fica
world_trim-key-goes = Sai
world_trim-key-guarded = Fica: algo importante perto
world_trim-key-pinned = Fixado à mão
world_trim-key-picked = Tirar à mão
world_trim-key-important = Tirar à mão, mas ali há algo importante
world_trim-plan-chunks = { $n ->
        [one] Sai { $n } chunk
       *[other] Saem { $n } chunks
    } de { $all }
world_trim-plan-size = O terreno do mundo fica { $size } menor
world_trim-plan-backup = Os arquivos antigos vão primeiro para o backup, para que o aparo possa ser desfeito.
world_trim-plan-unreadable = Chunks que não deu para ler: { $n }. Eles ficam como estão.
world_trim-warn = { $n ->
        [one] Num lugar marcado à mão há algo importante
       *[other] Em lugares marcados à mão há algo importante
    }
world_trim-warn-time = Os jogadores estiveram lá até { $time }
world_trim-warn-mark = Perto: { $what }
world_trim-warn-near = Há algo valioso perto
world_trim-warn-finds = Lá tem: { $what }
world_trim-spare = Não tirar o importante
    .tip = Tirar a marca “{ world_trim-tool-cut }” dos lugares com algo importante. Eles vão ficar.
world_trim-show = Mostrar
    .tip = Mostrar esses lugares no mapa
world_trim-spared = { $n ->
        [one] Fica { $n } chunk com algo importante
       *[other] Ficam { $n } chunks com algo importante
    }
world_trim-shown = Lugares com algo importante: { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
world_trim-trimming = Aparando: { $done } de { $all }
world_trim-go = Aparar…
    .reading = Primeiro é preciso terminar de ler o mundo
    .none = Nada para tirar: mova o controle ou marque lugares à mão
    .game = Feche o jogo primeiro
    .elsewhere = Este mundo está na pasta de outro jogo. Escolha esse jogo no Modivi e então dá para aparar
world_trim-game-open = O jogo está aberto: feche-o e tente de novo.
world_trim-done = { $n ->
        [one] { $n } chunk tirado
       *[other] { $n } chunks tirados
    }, o terreno do mundo ficou { $size } menor
world_trim-skipped = Arquivos deixados como estavam: { $n }.
world_trim-stopped = O jogo está aberto. O aparo parou e os arquivos restantes não mudaram.

## The question before trimming
world_trim-ask = Aparar “{ $name }”?
world_trim-ask-what = Em “{ $place }” { $n ->
        [one] sai { $n } chunk
       *[other] saem { $n } chunks
    }. O terreno do mundo fica { $size } menor.
world_trim-ask-all = Todas as dimensões serão aparadas. Os chunks protegidos ficam em todas as dimensões. A seleção manual para remoção só vale aqui.
world_trim-ask-again = Quando alguém voltar a esses lugares, o jogo vai criá-los de novo, como eram antes dos jogadores: sem construções nem rastros.
world_trim-ask-backup = Os arquivos antigos vão para o backup. O espaço em disco é liberado quando você apagar esse backup em “{ history-title }” ou em “{ space-title }”.
world_trim-ask-undo = Dá para desfazer em “{ history-title }”. De preferência antes de jogar de novo neste mundo: desfazer devolve essas partes do mundo inteiras, como estão agora.
world_trim-ask-go = Aparar
world_trim-ask-wait = Espere alguns segundos e olhe mais uma vez o que vai sair

world_trim-close = Parar o aparo e fechar o Modivi após salvar esta região? Você pode desfazer as mudanças em “{ history-title }”.
world_trim-discard = Fechar e perder as marcas manuais de aparo de todas as dimensões?
world_trim-finishing = Terminando de salvar a região…
world_trim-cancelled = Aparo interrompido. As regiões restantes não mudaram.
world_trim-busy = Aguarde o fim das mudanças na fila.
