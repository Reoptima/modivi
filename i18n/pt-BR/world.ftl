# Texts of src/world.rs: the window of one world (its map, players and marks, trimming the land).

## The head and the tabs
world-reading = Lendo o mundo…
world-reading-n = Lendo o mundo: { $done } de { $all }
world-head-land = O terreno do mundo ocupa { $size }
# The same of a server's world, which has the tabs of the map and of the advancements alone.
world-head-server = Mundo de um servidor, só para olhar. O terreno ocupa { $size }
world-open-folder = Abrir a pasta do mundo
world-tab-map = Mapa
# The tab's tip in a server's world.
world-map-about = O mapa do mundo visto de cima e em 3D: estruturas, jogadores, as camas deles e o ponto de nascimento.
world-tab-advancements = Progressos
world-advancements-about = O que já foi alcançado neste mundo e o que falta: no próprio jogo e nos mods, para cada jogador.
world-tab-trim = Aparar
world-tab-copies = Cópias
world-copies-about = A partir de uma cópia, o mundo pode voltar a ser como era. As cópias feitas no próprio jogo ou por mods de backup também aparecem aqui.
world-tab-space = { space-title }

## Dimensions, named as the game names them in this language
world-dim-overworld = Superfície
world-dim-nether = Nether
world-dim-end = O End

## The map's side: colours and height
world-legend-today = hoje

## Players and marks
world-player-unknown = Jogador sem nome
world-mark-player = { $name }
world-mark-respawn = Cama ou âncora de renascimento: { $name }
world-mark-death = Última morte: { $name }
world-mark-spawn = Ponto de nascimento do mundo
world-mark-waypoint = Marcador “{ $name }”
world-mark-xaero-death = Marcador do Xaero: local da morte

## What does not appear in a world by itself
world-finds = Coisas valiosas
    .text = Coisas que nunca aparecem sozinhas num mundo. Baús e blocos que o próprio jogo coloca em estruturas não contam: eles voltam. Aparar não mexe nesses lugares.
# .line: the same as a line of its own, with a capital letter.
world-find-beacon = sinalizador
    .line = Sinalizador
world-find-diamond = bloco de diamante
    .line = Bloco de diamante
world-find-netherite = bloco de netherita
    .line = Bloco de netherita
world-find-shulker = caixa de shulker
    .line = Caixa de shulker
world-find-items = baú ou barril com coisas dentro
    .line = Baú ou barril com coisas dentro
world-find-portal = portal do Nether
    .line = Portal do Nether
world-find-opened = baú ou barril aberto
    .line = Baú ou barril aberto

## Under the pointer
world-here-nobody = Nenhum jogador esteve aqui
world-here-time = Os jogadores estiveram aqui { $time }
world-here-unreadable = Não deu para ler este chunk: ele fica como está
world-here-saved = Última vez: { $when }
world-here-size = O chunk ocupa { $size }
world-here-size-big = O chunk ocupa mais de 1 MB: fica num arquivo .mcc próprio
world-here-edge = Um chunk inacabado: o jogo só começou a criá-lo
world-minutes = { $n } min
world-hours = { $n } h

## Structures
world-structure = { $kind ->
        [village] Vila
        [mineshaft] Mina abandonada
        [stronghold] Fortaleza
        [fortress] Fortaleza do Nether
        [bastion] Bastião em ruínas
        [end_city] Cidade do End
        [mansion] Mansão da floresta
        [monument] Monumento do oceano
        [temple] Templo
        [hut] Cabana do pântano
        [igloo] Iglu
        [shipwreck] Naufrágio
        [ruins] Ruínas oceânicas
        [trail_ruins] Ruínas de trilha
        [outpost] Posto avançado de saqueadores
        [ancient_city] Cidade ancestral
        [trial_chambers] Câmaras do desafio
        [portal] Portal em ruínas
        [treasure] Tesouro enterrado
        [fossil] Fóssil do Nether
        [camp] Acampamento abandonado
       *[other] Estrutura
    }
world-structure-mod = { $name } ({ $mod_name })
