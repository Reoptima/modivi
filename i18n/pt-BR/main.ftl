main-logo-tip = Modivi — do latim modus vivendi, “jeito de conviver”: para que os mods convivam bem uns com os outros
main-help-tip = Como usar o programa: um tutorial curtinho
main-lang-tip = Idioma
main-tagline = ordem nos mods e mundos do Minecraft
main-game = Jogo
    .none = Não encontrado
    .tip = A instalação cujos mods o Modivi verifica. Normalmente a última em que você jogou.
    .tip-others = Qual instalação verificar: do launcher do Minecraft ou de outro launcher.
main-game-instance = { $name } ({ $launcher })
main-play = Jogar
    .open = Jogo aberto
main-play-running = O jogo já está aberto
main-play-lost = Vou abrir { $launcher ->
        [prism] o Prism Launcher
        [modrinth] o Modrinth App
        [curseforge] o CurseForge App
        [atlauncher] o ATLauncher
       *[official] o launcher do Minecraft
    }. Mas por enquanto não entre { $place }: lá você jogou com “{ $name }” e agora ele não está mais aqui, então tudo o que veio dele vai sumir. Como resolver isso está na página “Meu jogo”.
main-play-errors = Vou abrir { $launcher ->
        [prism] o Prism Launcher
        [modrinth] o Modrinth App
        [curseforge] o CurseForge App
        [atlauncher] o ATLauncher
       *[official] o launcher do Minecraft
    }. Mas antes corrija { $n } { $n ->
        [1] erro
       *[other] erros
    } na página “Meu jogo”: por causa { $n ->
        [1] dele
       *[other] deles
    }, o jogo pode não abrir.
main-play-ready = { $launcher ->
        [prism] Vou abrir o Prism Launcher — lá, inicie a instância “{ $game }”
        [modrinth] Vou abrir o Modrinth App — lá, inicie a instância “{ $game }”
        [curseforge] Vou abrir o CurseForge App — lá, inicie a instância “{ $game }”
        [atlauncher] Vou abrir o ATLauncher — lá, inicie a instância “{ $game }”
       *[official] Vou abrir o launcher do Minecraft — lá, clique em “Jogar”
    }
main-launcher-opening = Abrindo { $launcher ->
        [prism] o Prism Launcher
        [modrinth] o Modrinth App
        [curseforge] o CurseForge App
        [atlauncher] o ATLauncher
       *[official] o launcher do Minecraft
    }…
main-launcher-failed = Não foi possível abrir { $launcher ->
        [prism] o Prism Launcher
        [modrinth] o Modrinth App
        [curseforge] o CurseForge App
        [atlauncher] o ATLauncher
       *[official] o launcher do Minecraft
    }
main-play-none = { $launcher ->
        [prism] Prism Launcher
        [modrinth] Modrinth App
        [curseforge] CurseForge App
        [atlauncher] ATLauncher
       *[official] O launcher do Minecraft
    } não foi encontrado neste computador. Abra você mesmo.
main-refresh = Verificar de novo
    .tip = Olhar de novo os arquivos e as atualizações
main-checked = { $n ->
        [0] Ainda não há nada para verificar
        [1] { $n } arquivo verificado em { $whole },{ $tenths } s
       *[other] { $n } arquivos verificados em { $whole },{ $tenths } s
    }
main-offline = Sem conexão com o Modrinth — as atualizações não foram verificadas
main-offline-down = O Modrinth não está funcionando agora — as atualizações não foram verificadas
main-offline-closed = O Modrinth não deixa entrar a partir desta rede — as atualizações não foram verificadas
main-offline-busy = O Modrinth pede para esperar um minuto — as atualizações não foram verificadas
main-offline-old = O Modrinth não responde mais a esta versão do Modivi — atualize o Modivi
main-offline-clock = Parece que o relógio do computador está errado — as atualizações não foram verificadas
main-offline-swapped = Algo está interceptando a conexão com o Modrinth (um antivírus, a rede da escola ou do trabalho) — as atualizações não foram verificadas
main-offline-remembered = Os mods aparecem como o Modrinth os conhecia { $ago }.

main-nav-home = Meu jogo
main-nav-build = Meus mods
main-nav-catalog = Encontrar novidades
main-nav-crashes = Crashes
main-nav-more = Mais

main-running = O jogo está aberto agora
    .text = Dá para instalar e atualizar: tudo entra quando você fechar o jogo.
main-loading = Vendo o que você tem instalado…

main-loader = Atualizar o { $loader } para { $version }?
    .ok = Atualizar
    .note = Vou fazer o mesmo que o instalador do { $name }: adicionar a versão nova e mudar a sua instalação no launcher para ela. Os mods ficam onde estão.
    .note-own = Vou trocar no arquivo desta versão só as partes do { $name }; o resto fica como estava. Todas as instalações que abrem esta versão passam a ter o novo carregador. Seus mods continuam onde estão.
main-memory = Dar { $gb } GB de memória ao jogo?
    .ok = Dar
    .note = Vou mudar na sua instalação do launcher do Minecraft só a memória (em “[Argumentos da JVM](term-jvm-args)”, o número depois de -Xmx). O resto fica como estava.
main-close-launcher = Antes disso, feche o launcher do Minecraft, senão ele pode sobrescrever as configurações dele. Dá para desfazer tudo em “{ history-title }”.
main-update-files = { $kind ->
        [mods] Atualizar { $n } { $n ->
            [1] mod
           *[other] mods
        }?
        [packs] Atualizar { $n } { $n ->
            [1] pacote de recursos
           *[other] pacotes de recursos
        }?
        [shaders] Atualizar { $n } { $n ->
            [1] shader
           *[other] shaders
        }?
        [datapacks] Atualizar { $n } { $n ->
            [1] pacote de dados
           *[other] pacotes de dados
        }?
       *[files] Atualizar { $n } { $n ->
            [1] arquivo
           *[other] arquivos
        }?
    }
    .ok = Atualizar
# Going back to an older version picked in the versions window. $n: how many files.
main-rollback-check = Antes da troca, o Modivi vai verificar o arquivo baixado e os mods ativos. Se houver um novo conflito ou a verificação não terminar, o mod ficará como está.
main-back-files = { $n ->
        [1] Voltar para a versão antiga?
       *[other] Voltar para as versões antigas de { $n } arquivos?
    }
    .ok = Trazer de volta
main-remove-files = Tirar { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }?
    .ok = Tirar
main-remove-some = Tirar os selecionados ({ $n })?
main-off-files = Desativar { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }?
    .ok = Desativar mesmo assim
main-needed-by = “{ $name }” é necessário para: { $users }. Sem ele, eles vão parar de funcionar.
main-worlds-risk = Você jogou { $place } com “{ $name }”. Se entrar lá sem ele, tudo o que veio dele (construções, itens, criaturas) vai sumir para sempre. Enquanto você não entrar, nada se perdeu: dá para trazer o mod de volta.
main-update-line = { $name }: de { $from } para { $to }
# Several kinds of change at once: each one is a ticked line under it. $n: how many changes.
main-changes = Fazer { $n } { $n ->
        [one] mudança
       *[other] mudanças
    }?
    .ok = Fazer mudanças
main-group-off = O Modivi não resolve sozinho — dá para desativar
main-changes-left = { $n ->
        [1] Mais { $n } problema não tem botão: em “{ main-nav-home }”, o próprio problema diz o que fazer.
       *[other] Mais { $n } problemas não têm botão: em “{ main-nav-home }”, cada um diz o que fazer.
    }
# Lines of such a question. $name: the mod (or pack); $file: its file's name.
main-change-remove = Tirar “{ $name }” ({ $file })
main-change-off = Desativar “{ $name }”
main-change-on = Ativar “{ $name }”
# $to: the new version (may end with a mark like " (beta)").
main-change-update = Atualizar “{ $name }” para { $to }
# $file: the settings file, from the game folder (config/sodium-options.json).
main-change-config = Alterar o arquivo de configurações { $file }
main-change-other = Outra correção

main-switch-stopped = Não mexi nos mods: o launcher ficou na versão anterior do jogo

main-failed-error = Não foi possível: { $error }

main-check-head = { $folder } · { $game } · { $ms } ms
main-check-counts = mods { $mods }, bibliotecas { $libraries }, pacotes de recursos { $packs }, shaders { $shaders }, pacotes de dados { $datapacks }, no Modrinth { $known }
main-check-offline = O Modrinth não está disponível: { $error }
main-check-error = ERRO
main-check-warning = AVISO
main-check-info = INFO
main-check-update = ATUALIZE
main-check-crash = CRASH
main-check-page = Página do mod: { $url }
main-check-site = Site do { $loader }: { $url }
main-check-not-in-all = não entra em “Atualizar tudo”
main-check-came-back = já sumiu e voltou
main-check-quiet = não se repetiu: partidas tranquilas depois dele: { $n }
main-check-suspects = suspeitos: { $names }
main-check-changed = mudou desde a partida { $game }: { $list }
main-check-unchanged = mudou desde a partida { $game }: nada
main-check-button = botão

main-task-install = Instalar { $name }
main-task-installs = Instalar { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-updates = Atualizar { $n } { $n ->
    [one] mod
   *[other] mods
}
main-task-undo = Desfazer
main-task-changes = { $n } { $n ->
    [one] mudança
   *[other] mudanças
}
main-why-version = Isto era para a versão { $was } do jogo, mas agora a { $now } está instalada. Veja a lista de mods: as atualizações para a nova versão vão estar lá.

main-play-after = Primeiro instalo o que está na fila e depois abro o launcher sozinho.
main-play-after-set = O jogo vai abrir sozinho quando tudo estiver instalado. Clique de novo e eu não abro.
main-game-named = Instalação: { $game }
main-why-needed = Agora “{ $name }” é necessário para: { $users }. Se ainda quiser removê-lo, aperte “{ pages-remove }” de novo na lista de mods.

main-task-new-install = Criar a instalação “{ $name }”

main-why-copies-before = O mundo não foi copiado antes disso, então não mudei mais nada.
main-why-undo-before = A mudança anterior não foi desfeita por completo, então não mexo no resto: senão os arquivos se misturam. Sem desfazer: { $n } { $n ->
        [one] mudança
       *[other] mudanças
    }. Dá para desfazer de novo em “{ history-title }”.

main-task-key = Alterar uma tecla

main-task-distance = Alterar distâncias de renderização e simulação

main-task-move = Passagem para o Minecraft { $mc }
main-task-copy-world = Cópia do mundo “{ $name }”
main-task-world-back = Mundo “{ $name }” da cópia
main-worlds-stopped = Não trouxe os mundos de volta das cópias: primeiro todo o resto precisa voltar
