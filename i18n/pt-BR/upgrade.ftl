
upgrade-loading = Vendo quais versões do jogo já saíram…

upgrade-error = Não foi possível saber a lista de versões: { $error }


upgrade-newest = Você já tem a versão mais nova do jogo ({ $version }) — não há nada para verificar.

upgrade-target = Versão nova:

upgrade-check = Verificar

upgrade-snapshots = mostrar versões de teste

upgrade-snapshots-tip = Snapshots e pré-lançamentos: saem antes da versão de verdade

upgrade-ok = Já dá para passar para a { $version }

upgrade-ok-text = Para { $out } { $out ->
        [1] mod
       *[other] mods
    } já há versões para a versão nova{ $likely ->
        [0] {""}
        [1] , e mais um provavelmente vai abrir assim mesmo
       *[other] , e os outros { $likely } provavelmente vão abrir assim mesmo
    }.

# In place of it when there are no mods.
upgrade-ok-none = Este jogo não tem mods, então não há nada para verificar.
upgrade-wait = Nem todos os mods estão prontos para o Minecraft { $version }

upgrade-wait-text = Já saíram { $out } de { $all }{ $likely ->
        [0] {""}
        [1] , e mais 1 provavelmente vai abrir assim mesmo
       *[other] , e mais { $likely } provavelmente vão abrir assim mesmo
    }. { $wait } { $wait ->
        [1] mod ainda não vai abrir
       *[other] mods ainda não vão abrir
    }: dá para esperar — ou passar sem { $wait ->
        [1] ele, e eu o desativo
       *[other] eles, e eu os desativo
    }.

upgrade-go-title = Passar para a { $version }

upgrade-go-about = Vou atualizar o que já saiu, desativar o que lá não vai abrir e mudar o launcher. Primeiro eu mostro e pergunto; dá para desfazer com um botão.

upgrade-go-no-loader = Ainda não saiu { $loader } para a { $version } — por enquanto não dá para passar.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Com um botão, o Modivi só muda de versão jogos com Fabric ou Quilt, e este não tem carregador de mods. É só escolher { $version } no launcher.
upgrade-go-only-fabric-quilt = Com um botão só sei passar a partir de Fabric e Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Parece que esta versão do jogo foi configurada à mão. Não troco por conta própria: o que foi adicionado se perderia. O instalador do { $loader } coloca uma versão nova ao lado no launcher, e esta continua.
upgrade-go-theirs = Quem muda a versão deste jogo é o { $launcher }, nas configurações da instalação. Depois você atualiza aqui os mods para a versão nova. Uma nova ao lado também se cria lá.

upgrade-go-prism = Quem muda a versão desta instância é o próprio { $launcher }. Mas o Modivi pode instalar uma nova ao lado, com a { $version } e os seus mods.
upgrade-go-beside = { beside-way }…
upgrade-go = Passar para a { $version }…

upgrade-bar-tip = Os verdes já saíram, os azuis provavelmente vão abrir, os laranja ainda não, os cinza — não se sabe

upgrade-library = biblioteca
upgrade-held = precisa de { $library }, que ainda não saiu

upgrade-version = versão { $version }

upgrade-packs = Pacotes de recursos: saíram versões novas para { $ok } de { $all } (os pacotes muitas vezes funcionam mesmo sem atualizar).

upgrade-shaders = Shaders: saíram versões novas para { $ok } de { $all } (os pacotes muitas vezes funcionam mesmo sem atualizar).

upgrade-ready-out = já saíram
    .sub = há versões para ela
    .about = Já saíram: têm versões próprias para a versão nova

upgrade-ready-likely = provavelmente
    .sub = vão abrir assim mesmo
    .about = Provavelmente vão abrir: o autor não proibiu as versões novas, mas não é certo

upgrade-ready-not-yet = ainda não
    .sub = por enquanto não abrem
    .about = Ainda não saíram: por enquanto não vão abrir, é preciso esperar versões novas

upgrade-ready-unknown = não se sabe
    .sub = não está no Modrinth
    .about = Não se sabe: não estão no Modrinth — veja no site do autor

upgrade-switch = Passar para o Minecraft { $mc }?
    .ok = Passar para { $mc }

upgrade-switch-test = Esta é uma versão de teste do jogo: tem erros, e quase não saem mods para ela.

upgrade-switch-worlds = Há itens de mods { $place } que ainda não existem para o { $mc }. Não entre lá na versão nova até esses mods saírem — senão as coisas deles vão sumir para sempre.

upgrade-switch-up = Vou atualizar
    .card = vou atualizar
    .short = já há versões para ela
    .about = Vou baixar do Modrinth as versões feitas para o { $mc }. Os arquivos antigos vão para o backup.

upgrade-switch-keep = Vou deixar
    .card = vou deixar
    .short = provavelmente vão abrir
    .about = Não mexo nestes mods — ao lado de cada um diz o porquê. Provavelmente vão abrir assim mesmo, mas não é certo.

upgrade-switch-off = Vou desativar
    .card = vou desativar
    .short = por enquanto não abrem
    .about = Ainda não há versões novas, e as antigas não abrem no jogo novo. Os arquivos ficam: você ativa quando saírem. Se tirar a marca, o mod continua ativado — e o jogo provavelmente não vai abrir com ele.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — precisa de { $library }, que ainda não saiu
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — mod novo, sem ele não funciona: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Verificados só em parte, não deu para ler antes uma parte do arquivo: { $names }

upgrade-step-worlds =
    Copio
    os mundos
    .tip = Antes da passagem, faço cópias dos mundos marcados. Se uma só falhar, a passagem não começa.
upgrade-step-loader =
    { $name } { $loader }
    para o { $mc }
    .tip = Vou instalar o carregador de mods da versão nova e mudar a sua instalação do launcher para ele. A memória e as outras configurações ficam.

upgrade-step-mods =
    Atualizo
    e desativo mods
    .tip = Só baixo as versões novas do Modrinth e verifico. Não apago nada: os arquivos antigos vão para o backup e os desativados ficam na pasta.

upgrade-step-play =
    “Jogar”:
    o launcher baixa o jogo
    .tip = O launcher baixa o jogo { $mc } quando você clicar em “Jogar”. Leva alguns minutos.

upgrade-step-undo =
    Se desistir:
    “Desfazer”
    .tip = Tudo volta com um botão em “{ history-title }”. Os mundos que você já abriu na versão nova voltam das cópias feitas antes da passagem.

upgrade-window-how = COMO VAI SER

upgrade-window-mods = O QUE VAI ACONTECER COM OS MODS


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
