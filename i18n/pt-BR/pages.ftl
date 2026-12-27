pages-remove = Tirar
pages-switch-on = Ativar
    .tip = Ativar de novo. O arquivo não foi a lugar nenhum: ele só volta a funcionar.
pages-switch-off = Desativar
    .tip = Desativar sem apagar o arquivo. Para ativar de volta, use este mesmo interruptor.
pages-other-versions = Outras versões
pages-update = Atualizar{ $tag }
pages-new-version-tip = Versão nova: { $version }
pages-try-off-tip = Desativo sem apagar. Se o crash sumir, a culpa é dele. Para ativar de volta, é só um botão.
pages-pill-off = desativado
pages-pill-gone = tirado do Modrinth
pages-pill-unknown = não é do Modrinth
pages-opens-in-browser = Vai abrir no navegador

pages-tab-mods = Mods
pages-tab-mods-about = Os mods acrescentam coisas novas ao jogo. Clique em um mod e abre a página dele, com imagens e descrição.
pages-tab-libraries = Bibliotecas
pages-tab-libraries-about = Bibliotecas: não acrescentam nada sozinhas, mas sem elas outros mods não funcionam.
pages-tab-packs = Pacotes de recursos
pages-tab-packs-about = Mudam as imagens e os sons. Os que estão ativados agora no jogo ficam com o interruptor verde à direita.
pages-tab-shaders = Shaders
pages-tab-shaders-about = Deixam a luz e as sombras lindas (precisa do mod Iris). Só um pode ficar ativado.
pages-tab-datapacks = Pacotes de dados
pages-tab-datapacks-about = Ficam dentro dos mundos — cada mundo tem os seus. São ativados no próprio jogo (ao criar um mundo ou com o comando /datapack).
pages-tab-crashes-about = Eu analiso os relatórios de crash: o que quebrou, quais mods estão envolvidos e o que tentar. Os crashes iguais ficam juntos.
pages-tab-upgrade = Nova versão do jogo
pages-tab-upgrade-about = Vai atualizar o Minecraft? Veja antes quais mods já saíram para a versão nova — e, quando estiver pronto, passe para ela com um botão.

pages-state-errors = O jogo pode não abrir
pages-state-errors-text = { $n ->
        [1] Foi encontrado { $n } problema
       *[other] Foram encontrados { $n } problemas
    }. { $how ->
        [all] { $n ->
            [1] Ele tem, à direita, um botão que resolve.
           *[other] Cada um tem, à direita, um botão que resolve.
        }
        [off] Cada um tem um botão à direita. O que o Modivi não consegue resolver sozinho, o botão desativa: o mod fica no lugar e dá para ativar de novo.
       *[some] Onde há um botão à direita, ele resolve. Para os outros, o próprio problema diz o que fazer.
    }
pages-state-crashed = O jogo deu crash há pouco
pages-state-crashed-text = Olhe em “Crashes”: lá está a análise — o que quebrou, quem está envolvido e o que tentar.
pages-state-warns = Há coisas para arrumar
pages-state-warns-text = { $how ->
        [some] O jogo provavelmente vai abrir, mas é melhor arrumar algumas coisas.
       *[other] O jogo provavelmente vai abrir, mas é melhor arrumar algumas coisas: cada problema abaixo tem um botão.
    }
pages-off-tip = O Modivi não consegue resolver isso sozinho. O mod é desativado e o arquivo fica no lugar: dá para ativar de novo pelo interruptor em “{ main-nav-build }”.
# Hovering "and 3 more" (causes-more) in a card about several mods. $names: all of them, one on a line.
pages-rest = { $names }
pages-state-missing = Jogo não encontrado
pages-state-missing-text = Escolha uma versão do Minecraft no launcher e inicie o jogo pelo menos uma vez.
pages-state-ok = Tudo pronto para jogar
pages-state-ok-text = O jogo deve abrir sem surpresas.
# The same, for a game without a mod loader while there are mods in the folder.
pages-state-ok-plain = O Minecraft normal vai abrir: os mods ficam na pasta e não vão funcionar.
# The same, for Forge on Minecraft 1.12 and older, whose mods Modivi cannot read.
pages-state-ok-old = Nenhum arquivo danificado. O Modivi não sabe o que falta para os mods do Minecraft 1.12 e anteriores: os próprios mods nem sempre informam isso.

pages-home-play = Jogar
pages-home-play-anyway = Jogar mesmo assim
pages-home-fix-all = Resolver tudo
    .tip = Vou aplicar as correções disponíveis, exceto mods fixados e mudanças já na fila.
# The same button when there is one problem: it has one button of its own, and this does the same.
pages-home-fix-one = Resolver
pages-home-crash-look = Ver o crash
pages-home-todo = O que fazer
pages-home-crash = O jogo deu crash em { $when }
    .text = A análise já está pronta: o que quebrou e o que tentar.
    .button = Ver
pages-ups-new = Saíram versões novas: { $n }
    .text = Antes de atualizar, vou verificar quais delas funcionam com os outros mods.
    .button = Verificar e atualizar
pages-ups-can = { $kind ->
        [mods] { $n ->
            [1] Dá para atualizar { $n } mod
           *[other] Dá para atualizar { $n } mods
        }
        [packs] { $n ->
            [1] Dá para atualizar { $n } pacote de recursos
           *[other] Dá para atualizar { $n } pacotes de recursos
        }
        [shaders] { $n ->
            [1] Dá para atualizar { $n } shader
           *[other] Dá para atualizar { $n } shaders
        }
        [datapacks] { $n ->
            [1] Dá para atualizar { $n } pacote de dados
           *[other] Dá para atualizar { $n } pacotes de dados
        }
       *[files] { $n ->
            [1] Dá para atualizar { $n } arquivo
           *[other] Dá para atualizar { $n } arquivos
        }
    }
    .text = { $held ->
        [0] Não é obrigatório. Antes de atualizar, eu mostro o que há de novo.
        [1] Mais { $held } versão nova ainda não funciona com os outros mods.
       *[other] Mais { $held } versões novas ainda não funcionam com os outros mods.
    }
    .button = Atualizar { $n }
pages-ups-held = Versões novas que ainda não servem: { $n }
    .text = Elas não funcionam com seus outros mods. Quando sair algo novo, eu verifico de novo.
    .button = Por quê?
    .tip = Mostro quais mods atrapalham e o que dá para fazer
pages-ups-look = Ver
pages-held = A versão nova ainda não serve
    .tip = A versão { $version } não funciona com seus outros mods. Clique e eu mostro por quê.
# The card over the list while mods with updates are ticked in it. $n: how many of the $all updates.
pages-update-picked = { $n } de { $all } { $all ->
        [1] atualização selecionada
       *[other] atualizações selecionadas
    }
    .text = Antes de atualizar, eu mostro o que há de novo.
    .button = Atualizar escolhidos { $n }
pages-home-worlds = Seus mundos
    .about = Cada mundo lembra quais mods ele precisa
    .folder = Pasta do mundo: “{ $folder }”
pages-home-played = Você jogou { $when }
pages-home-world-open = Editar / verificar
pages-home-world-ok = Todos os mods estão aqui
    .tip = Todos os mods com que se jogou neste mundo estão instalados e ativados.
# A world played with mods, while the game shown has no mod loader. Short, as the two around it.
pages-home-world-plain = Precisa de mods
    .tip = Não entre neste mundo sem mods: tudo o que vem deles vai sumir. Primeiro escolha lá em cima uma versão do jogo com mods.
pages-home-world-lacking = { $n ->
        [1] Falta { $n } mod
       *[other] Faltam { $n } mods
    }
    .tip = Por enquanto não entre neste mundo: tudo o que vem desses mods vai sumir. Estão faltando: { $names }. O botão que resolve isso está acima, em “O que fazer”.
pages-home-last = { $what } — { $when }
pages-home-undo = Desfazer
    .tip = Voltar como estava. Antes mostro o que exatamente vai voltar.
pages-home-history = Todo o histórico
pages-build-about = Tudo o que está no jogo { $game }
pages-build-add = Adicionar algo novo
# Next to it on the mods' tab: one's own .jar, picked in the system's window.
pages-build-file = Mod de arquivo…
    .tip = Vou instalar o seu próprio mod a partir de um arquivo .jar — por exemplo, um baixado do site do autor. Primeiro eu confiro e só depois pergunto. Você também pode arrastar o arquivo para a janela.
pages-build-file-pack = Pacote de recursos de arquivo…
    .tip = Vou instalar um pacote de recursos a partir de um arquivo .zip — por exemplo, um baixado do site do autor. O seu arquivo fica onde está. Você também pode arrastar o arquivo para a janela.
pages-build-file-shader = Shader de arquivo…
    .tip = Vou instalar um shader a partir de um arquivo .zip — por exemplo, um baixado do site do autor. O seu arquivo fica onde está. Você também pode arrastar o arquivo para a janela.
pages-show-updates-n = Com atualizações · { $n }
pages-update-all = Atualizar tudo { $n }
    .tip = Vou atualizar os arquivos ativos desta aba. Primeiro vou mostrar as novidades.
pages-libraries-fold = Bibliotecas · { $n }
    .show = Mostrar
    .hide = Ocultar

pages-notes = Só para você saber: não precisa mexer
pages-notes-hint = Marque o que você quer tirar: podem ser vários de uma vez
pages-notes-unused = Bibliotecas sobrando
    .count = { $n } { $n ->
        [one] biblioteca
       *[other] bibliotecas
    } sobrando
    .why = Elas servem para outros mods, mas agora nenhum usa. Dá para tirá-las.
pages-notes-unknown = Mods que não são do Modrinth
    .count = { $n } { $n ->
        [one] mod que não é
       *[other] mods que não são
    } do Modrinth
    .why = Foi você que baixou, do CurseForge, do GitHub ou do site do autor? Então está tudo certo. Se não lembra de onde vieram, é melhor tirar.
pages-notes-old = Há muito tempo sem atualização
    .count = { $n } há muito tempo sem atualização
    .why = Enquanto funcionarem, tudo bem. Se pararem de funcionar, o botão “{ care-similar }” ajuda a achar um substituto.
pages-notes-rest = Outras coisas
    .count = { $alone ->
        [yes] { $n } { $n ->
            [one] aviso
           *[other] avisos
        }
       *[no] e mais { $n }
    }
pages-notes-years = Há mais de { $years ->
        [1] um ano
       *[other] { $years } anos
    }
pages-notes-archived = Os autores não o desenvolvem mais
pages-notes-folder = Pasta “{ $folder }” dentro da pasta “{ $mods }”
    .why = Dentro dela há { $n } { $n ->
        [one] mod
       *[other] mods
    }: o jogo não carrega mods de subpastas
pages-notes-loader = Saiu { $loader } { $version }
    .why = Você tem { $have }.{ $how ->
        [launcher] {" "}Quem instala é { $launcher }: dá para atualizar nas configurações da instância.
        [own] {" "}Parece que esta versão do jogo foi configurada à mão, por isso o Modivi não mexe nela: o instalador coloca uma nova ao lado, sem o que foi adicionado aqui.
       *[here] {""}
    } Não é obrigatório atualizar, mas alguns mods novos precisam dessa versão
pages-notes-format = { $kind ->
        [data] Pacote de dados do mundo “{ $world }” para outra versão do jogo: pode não funcionar. Agora está desativado
       *[pack] Para outra versão do jogo: parte das imagens pode ficar errada. Agora está desativado
    }
pages-notes-over = Troca { $n } { $n ->
        [one] imagem
       *[other] imagens
    } de “{ $other }”. Isso é normal — é assim que os pacotes funcionam
pages-notes-server = Serve só para servidores: no jogo normal ele não faz nada
pages-notes-clash = Pode funcionar mal junto com “{ $other }” — quem diz isso é o autor de um dos dois
pages-notes-stray = Está na pasta “{ $folder }”. O jogo não precisa dele, e ele não atrapalha
pages-notes-gone = Ativado no jogo, mas o arquivo não existe. Ao iniciar, o próprio jogo vai tirá-lo da lista
pages-notes-similar-tip = Abro a página do mod na parte dos mods parecidos
pages-remove-tip = { $n ->
    [1] O arquivo não é apagado — dá para desfazer em “{ history-title }”
   *[other] Os arquivos não são apagados — dá para desfazer em “{ history-title }”
}
pages-issue-mod-page = Site do mod
pages-issue-mod-page-tip = Vou abrir no navegador o site que está indicado no próprio arquivo do mod:
    { $url }

pages-issue-loader-site = Site do { $loader }
pages-issue-loader-site-tip = Vou abrir no navegador o site do { $loader }. Baixe lá o instalador, execute-o e escolha { $place ->
        [server] { common-install-server } e depois a pasta deste servidor. O instalador vai avisar que ela não está vazia: é normal
       *[game] { common-install-client }
    }. Seus mods continuam onde estão.
    { $url }
# The same, for Fabric and Quilt: their installers have no such button.
pages-issue-loader-site-tip-own = Vou abrir no navegador o site do { $loader }. Baixe lá o instalador e execute-o: a versão nova aparece no launcher ao lado desta. Seus mods continuam onde estão.
    { $url }

pages-search-hint = { $tab ->
    [packs] Procurar nos pacotes de recursos ({ $keys })
    [shaders] Procurar nos shaders ({ $keys })
    [datapacks] Procurar nos pacotes de dados ({ $keys })
   *[mods] Procurar nos mods ({ $keys })
}
pages-found = Mostrando { $shown } de { $all }
pages-found-layout = Mostrando { $shown } de { $all }. Parece que outro layout de teclado estava ativado: procurando “{ $query }”.
pages-show-all = Todos
pages-show-updates = Com atualizações
pages-show-off = Desativados
pages-show-unknown = Não são do Modrinth
pages-mismatch = Um mod precisa de outra versão do Minecraft.
pages-clash = Dois mods não funcionam juntos.
pages-separate = Atualização normal. O problema com { $name } vai continuar.
pages-problems = Com problemas
pages-no-problems = Nenhum problema encontrado
pages-sort-problems = Problemas primeiro
pages-review = Analisar
pages-later = Para depois
pages-sort-name = Por nome
pages-sort-newest = Novos primeiro
pages-sort-biggest = Grandes primeiro
# For a screen reader: the name of the list that picks how the rows are shown.
pages-view = Como mostrar
pages-view-list = Só uma lista
pages-view-series = Séries e complementos
pages-view-authors = Por autores
pages-view-categories = Por categorias
pages-bulk-hint = — marque com as caixinhas para ativar, desativar ou atualizar vários de uma vez
pages-bulk-update = Atualizar ({ $n })

pages-empty-none = { $tab ->
    [packs] Ainda não há pacotes de recursos
    [shaders] Ainda não há shaders
    [datapacks] Ainda não há pacotes de dados
   *[mods] Ainda não há mods
}
pages-empty-find = { $tab ->
    [packs] Encontrar pacotes de recursos
    [shaders] Encontrar shaders
    [datapacks] Encontrar pacotes de dados
   *[mods] Encontrar mods
}
pages-empty-found = { $tab ->
    [packs] Nenhum pacote de recursos corresponde a “{ $query }”
    [shaders] Nenhum shader corresponde a “{ $query }”
    [datapacks] Nenhum pacote de dados corresponde a “{ $query }”
   *[mods] Nenhum mod corresponde a “{ $query }”
}
    .text = Confira como está escrito ou procure algo novo no Modrinth.
pages-empty-found-in = { $tab ->
    [packs] Em “{ $filter }”, nenhum pacote de recursos combina com “{ $query }”
    [shaders] Em “{ $filter }”, nenhum shader combina com “{ $query }”
    [datapacks] Em “{ $filter }”, nenhum pacote de dados combina com “{ $query }”
   *[mods] Em “{ $filter }”, nenhum mod combina com “{ $query }”
}
pages-empty-show = { $show ->
    [updates] Nenhuma atualização: aqui está tudo em dia
    [off] Nada desativado: aqui está tudo ativado
   *[unknown] Aqui está tudo no Modrinth
}
pages-empty-show-all = Mostrar tudo
pages-empty-all = { $tab ->
    [packs] Procurar em todos os pacotes de recursos ({ $n })
    [shaders] Procurar em todos os shaders ({ $n })
    [datapacks] Procurar em todos os pacotes de dados ({ $n })
   *[mods] Procurar em todos os mods ({ $n })
}
pages-empty-clear = Limpar a busca
pages-empty-catalog = Procurar “{ $query }” no Modrinth

pages-group-world = Mundo “{ $name }”
pages-group-series = Série “{ $name }”
pages-group-addons = “{ $name }” e complementos
pages-group-other-authors = Outros autores
pages-group-no-category = Sem categoria
pages-group-alone = Sozinhos

pages-row-spare = cópia a mais: ao lado está a { $version } — o jogo vai usar só uma
pages-row-not-mod = não parece um mod — o jogo não vai carregá-lo
pages-row-not-mod-why = não parece um mod — o jogo não vai carregá-lo ({ $why })
pages-row-unused = agora ninguém precisa dele
pages-row-needed = necessário para: { $names }
pages-row-remove-tip = Vou colocar no backup — dá para desfazer em “{ history-title }”
# For a screen reader: a row of a list, said as the button that opens its page. $name; $version when $known is
# yes; $on: no when it is switched off (then said with the grey mark of the row).
pages-row-name = { $known ->
       *[yes] { $on ->
            [no] { $name }, { $version }, { pages-pill-off }
           *[yes] { $name }, { $version }
        }
        [no] { $on ->
            [no] { $name }, { pages-pill-off }
           *[yes] { $name }
        }
    }
# For a screen reader: a button that every row has, said with the row's mod. $button: its words.
pages-row-button = { $button }: { $name }

pages-crashes-none = Não houve crashes
pages-crashes-none-text = Se o jogo fechar do nada, aqui vai aparecer o que quebrou, quais mods estão envolvidos e o que tentar.
pages-crashes-calm = Agora está tudo calmo
pages-crashes-calm-text = Os últimos crashes não se repetiram mais. Abaixo, o que aconteceu naquela hora, por precaução.
pages-crashes-fresh = O jogo deu crash há pouco: { $n } { $n ->
        [1] causa
       *[other] causas
    }
pages-crashes-fresh-text = Os crashes iguais ficam juntos. De cada um: o que quebrou, quais mods estão envolvidos e o que tentar.
pages-crashes-old = Crashes antigos — não se repetiram mais ({ $n })
pages-crashes-new = O jogo deu crash. O que quebrou e o que tentar: em “{ main-nav-crashes }”.
pages-crashes-new-startup = O jogo não abriu. Por que e o que fazer: em “{ main-nav-crashes }”.

pages-crash-report = O jogo deu crash{ $n ->
        [1] {""}
       *[other] {" "}{ $n } vezes
    }
pages-crash-startup = O jogo não abriu{ $n ->
        [1] {""}
       *[other] {" "}{ $n } vezes
    }
pages-crash-driver = O driver da placa de vídeo falhou{ $n ->
        [1] {""}
       *[other] {" "}{ $n } vezes
    }
pages-crash-memory-out = O computador ficou sem memória{ $n ->
        [1] {""}
       *[other] {" "}{ $n } vezes
    }

pages-crash-open-log = Abrir o registro
pages-crash-open-report = Abrir o relatório
pages-crash-open-tip = Vai abrir no Bloco de Notas
pages-crash-open-gz-tip = Vou mostrar o arquivo na pasta: ele está compactado
pages-crash-where = Onde quebrou: { $kind ->
        [block] bloco
        [mob] criatura
        [item] item
       *[picture] imagem
    } “{ $name }”
pages-crash-suspects = Quem está envolvido
pages-crash-pack = pacote de recursos: muda justamente aquilo em que o jogo quebrou, e estava ativado na hora
pages-crash-pack-off-tip = Vou desativar o pacote nas opções do jogo. Para ativar de volta, é só um botão.
pages-crash-calm = Depois disso você jogou mais { $n } { $n ->
        [1] vez
       *[other] vezes
    }, e o crash não se repetiu.
pages-crash-after = Os crashes começaram depois de mudanças de { $ago }: { $steps }{ $rest ->
        [0] {""}
       *[other] {" "}e mais { $rest }
    }. Se antes disso tudo funcionava, volte como estava.
pages-crash-undo = Voltar como estava
pages-crash-changed-since = Depois deste crash você já mudou mods ({ $ago }). Entre no jogo e veja se ele se repete.
pages-crash-later = Depois disso o jogo abriu, mas ainda não houve uma partida em que você entrou num mundo e saiu em paz. Assim que houver, este crash vai para os antigos.
pages-crash-came-back = Este crash já tinha sumido e depois voltou.
pages-crash-details = Detalhes
pages-crash-hide = Ocultar na página inicial
pages-crash-show = Mostrar na página inicial
pages-crash-started = O jogo já iniciou depois disso.
pages-crash-shaders = Shaders durante os crashes: { $list }
pages-crash-shaders-off = desativados
pages-crash-memory = O jogo tinha até { $memory } de memória
pages-crash-mib = MB
pages-crash-times = Quando: { $list }

pages-changed-none = Desde a última partida sem crash ({ $calm }), os mods e os pacotes de recursos não mudaram.
pages-changed-head = O que mudou desde a última partida sem crash ({ $calm })
pages-changed-pack-on = Pacote de recursos “{ $name }” ativado
pages-changed-pack-off = Pacote de recursos “{ $name }” desativado
pages-changed-added-mod = Mod “{ $name }” { $version } adicionado
pages-changed-added-library = Biblioteca “{ $name }” { $version } adicionada
pages-changed-removed-mod = Mod “{ $name }” tirado
pages-changed-removed-library = Biblioteca “{ $name }” tirada
pages-changed-version = “{ $name }”: era a versão { $then }, agora é a { $now }
pages-changed-suspect = ele também está envolvido no crash
pages-changed-versions-tip = Dá para voltar para a versão anterior, { $version }
pages-changed-more = e mais { $n } { $n ->
        [1] mudança
       *[other] mudanças
    }

pages-tip-memory = Colocar { $gb } GB
pages-tip-memory-tip = Vou mudar a memória na sua instalação do launcher. Dá para desfazer em “{ history-title }”.
pages-tip-copy-path = Copiar o caminho
pages-tip-copied = Copiado
pages-tip-graphics = Configurações de gráficos
pages-tip-graphics-tip = Vão abrir as configurações de gráficos do Windows
pages-tip-versions-tip = Instalar outra versão deste mod
pages-tip-cleanup-tip = Quanto espaço cada coisa ocupa, e apagar o que é velho

pages-why-named = o carregador de mods o citou
pages-why-owner = { $kind ->
        [block] é um bloco dele
        [mob] é uma criatura dele
        [item] é um item dele
        [picture] é uma imagem dele
       *[other] é uma coisa dele
    }
pages-why-code = o código dele estava rodando na hora do erro
pages-why-mixin = encaixou o próprio código no jogo bem onde ele quebrou
pages-why-engine = quase todos os erros passam por ele — ele quase nunca tem culpa
pages-why-gone = agora não está instalado
pages-why-updated = foi atualizado desde então: era { $then }, agora é { $now }

pages-authors-looking = Vendo se os autores do mod conhecem este erro…
pages-authors-search = Procurar entre os autores do mod
pages-authors-search-tip = Vou procurar relatos de erro parecidos na página do mod no GitHub
pages-authors-error = Não foi possível procurar entre os autores: { $error }
pages-authors-none = Não foram achados relatos parecidos entre os autores do mod.
pages-authors-open = Abrir a página de erros do mod
pages-authors-open-tip = Lá você pode contar o crash para os autores
pages-authors-known = Os autores do mod conhecem este erro
pages-authors-alike = Os autores do mod têm algo parecido — talvez seja este
pages-authors-report = { $name } · #{ $number } · { $state ->
        [open] ainda sem correção
        [fixed] marcado como corrigido: uma versão nova do mod vai ajudar
       *[closed] fechado sem correção
    } · atualizado em { $when }

pages-settings-mod-tip = As configurações deste mod — as mesmas do próprio mod
pages-settings-shader-tip = As configurações deste shader — as mesmas do Iris

pages-one-shader = Escolha um shader. Só é possível usar um por vez.

pages-fix-wait = As correções já estão na fila ou as versões estão fixadas.
