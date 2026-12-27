# Texts of src/space.rs: «Место на диске», what takes room and what can be freed.

space-title = Espaço em disco
space-tile = Quanto ocupam seus mundos, mods e caches, e o que dá para liberar.
space-about = O que ocupa espaço na pasta do jogo e o que dá para tirar sem perder nada.
space-counted = Contado { $when }
space-counting = Contando…
space-again = Contar de novo
    .tip = Ler todas as pastas de novo, não só as que mudaram
space-first = Estou contando quanto ocupa cada coisa. Não precisa esperar: isso roda em segundo plano.
space-folder = Pasta do jogo — { $size }
space-everything = Com os jogos de outros launchers — { $size }
space-reveal = Mostrar na pasta

space-group-worlds = Mundos
space-group-caches = Caches e dados de mods
space-group-build = Mods, pacotes de recursos e configurações
space-group-game = Arquivos do jogo e do launcher
space-group-yours = Capturas, mapas e gravações
space-group-logs = Registros e relatórios de crashes
space-group-modivi = Dados do Modivi
space-group-other = Outros

space-label-needed = necessário para o jogo
    .tip = Sem isso, o jogo ou os mods não abrem.
space-label-regen = é recriado sozinho
    .tip = O mod ou o programa cria isso de novo quando precisar. O próprio mod diz isso.
space-label-leftover = sobra de um mod removido
    .tip = O mod que precisa disso não está mais neste jogo.
space-label-old = antigo
    .tip = Arquivos antigos que não são mais usados.
space-label-yours = seu
    .tip = Mundos, capturas e mapas. Eles não voltam sozinhos, por isso não estão em “{ space-free-title }”.

space-what-world =
    .tip = O mundo sem os caches de mods: terreno, jogadores, itens. Clique em “Detalhes” para ver o que tem nele.
space-what-mods = Mods
    .tip = A pasta mods: os mods deste jogo.
space-what-packs = Pacotes de recursos
    .tip = A pasta resourcepacks.
space-what-shaders = Shaders
    .tip = A pasta shaderpacks.
space-what-config = Configurações de mods
    .tip = A pasta config: as configurações dos mods.
space-what-versions = Versões do jogo
    .tip = O próprio jogo, de cada versão que o launcher instalou.
space-what-libraries = Bibliotecas
    .tip = Partes do jogo e do carregador de mods que o launcher baixa.
space-what-assets = Sons e idiomas do jogo
    .tip = A pasta assets: sons, músicas e idiomas de todas as versões do jogo. O launcher baixa isso.
space-what-runtime = Java para o jogo
    .tip = O Java que o launcher baixou para abrir o jogo.
space-what-launcher = Arquivos do launcher
    .tip = Registros, configurações e arquivos temporários do próprio launcher do Minecraft (bin, webcache2). Não se sabe quais deles são recriados sozinhos.
space-what-screenshots = Capturas de tela
    .tip = As imagens que você tirou no jogo (F2).
space-what-xaero-map = Mapa do Xaero's World Map
    .tip = O mapa dos lugares por onde você passou, em mundos e servidores. Não é cache: ele não volta sozinho.
space-what-xaero-points = Marcadores do Xaero's Minimap
    .tip = Marcadores no minimapa: casa, mina, portais.
space-what-journeymap = Mapa do JourneyMap
    .tip = O mapa dos lugares por onde você passou, com os marcadores dele. Ele não volta sozinho.
space-what-logs = Registros do jogo
    .tip = O que o jogo escreveu sobre si mesmo na última vez que abriu.
space-what-old-logs = Registros antigos do jogo
    .tip = Registros compactados de aberturas anteriores (arquivos .log.gz).
    .after = Os registros de aberturas anteriores vão embora. O jogo escreve os novos sozinho.
space-what-crashes = Relatórios de crashes
    .tip = Os 10 últimos relatórios: mostram por que o jogo fechou.
space-what-old-crashes = Relatórios de crashes antigos
    .tip = Todos os relatórios de crashes menos os 10 últimos.
    .after = Os 10 últimos relatórios ficam.
space-what-backups = Cópias para “{ history-title }”
    .tip = Aqui o Modivi guarda os arquivos substituídos e removidos, para que qualquer mudança possa ser desfeita.
space-what-old-backups = Cópias com mais de um mês
    .tip = Cópias de arquivos de mudanças feitas há mais de um mês.
    .after = Essas mudanças não poderão mais ser desfeitas em “{ history-title }”.
space-what-icons = Ícones de mods
    .tip = Um estoque de imagens para a lista de mods.
    .after = Os ícones são baixados de novo quando precisar.
space-what-modivi = O resto do Modivi
    .tip = O que o Modivi lembra sobre mods e mundos para verificar mais rápido.
space-what-voxy = Voxy: terreno distante
    .tip = O Voxy guarda aqui o terreno distante deste mundo, para desenhá-lo muito além da distância normal.
    .after = O Voxy cria isso de novo sozinho: ao seu redor enquanto você joga, e o mundo inteiro de uma vez com o comando /voxy import current nesse mundo.
space-what-voxy-servers = Voxy: terreno distante de servidores
    .tip = O Voxy guarda aqui o terreno distante dos servidores onde você jogou.
    .after = O terreno distante dos servidores vai embora. Ele volta quando você jogar lá de novo.
space-what-vss = { $name }: reserva de terreno
    .tip = O mod prepara aqui o terreno distante com antecedência, para mostrá-lo mais rápido. O próprio mod diz que são dados derivados e que apagá-los é sempre seguro.
    .after = O mod cria a reserva de novo quando precisar.
space-what-vss-client = { $name }: dados do mod
    .tip = O que o mod baixou dos servidores, e os arquivos de trabalho dele.
space-what-dh = Distant Horizons: terreno distante
    .tip = O Distant Horizons guarda aqui o terreno distante deste mundo.
    .after = Se o Distant Horizons estiver no jogo, ele cria isso de novo sozinho.
space-what-dh-servers = Distant Horizons: terreno distante de servidores
    .tip = O Distant Horizons guarda aqui o terreno distante dos servidores onde você jogou.
    .after = O terreno distante dos servidores vai embora. Ele volta onde você for de novo.
space-what-bobby = Bobby: terreno de servidores
    .tip = O Bobby lembra o terreno que um servidor mandou, para ver mais longe do que o servidor permite.
    .after = O terreno lembrado vai embora. O Bobby lembra de novo quando você jogar lá.
space-what-fabric = Fabric: cópias de mods aninhados
    .tip = A cada abertura, o Fabric coloca aqui os mods que estão dentro de outros mods. As cópias antigas ficam.
    .after = O Fabric coloca de novo as cópias necessárias na próxima vez que o jogo abrir.
space-what-mixin = Mixin: cópias para depuração
    .tip = Cópias do código alterado do jogo, para achar erros. O próprio Mixin as apaga a cada abertura.
    .after = Nada se perde: são só cópias para depuração.
space-what-recordings = { $name }: gravações
    .tip = Gravações do jogo ou de vozes que você fez. Elas não voltam sozinhas, por isso o Modivi nunca sugere apagá-las.
space-what-replay-cache = ReplayMod: arquivos para assistir
    .tip = O ReplayMod prepara aqui as gravações para assistir e as tira sozinho depois de uma semana.
    .after = O ReplayMod as prepara de novo quando você abrir uma gravação.
space-what-world-backups = Cópias de mundos
    .tip = Cópias de mundos feitas pelo jogo ou por um mod de cópias. Se algo acontecer com um mundo, dá para recuperá-lo de uma cópia. As que sobram podem ser apagadas.
space-what-web-map = { $name }: mapa para o navegador
    .tip = Imagens do mapa do mundo que o mod desenha para ver no navegador. O mod as desenha de novo sozinho, mas pode levar horas, por isso o Modivi não sugere apagá-las.
space-what-voxelmap = Mapa do VoxelMap
    .tip = O mapa dos lugares por onde você passou nos servidores. Ele não volta sozinho.
space-what-schematics = Plantas de construções
    .tip = Plantas de construções do Litematica e do Create. São suas: não voltam sozinhas.
space-what-farsight = Farsight: terreno de servidores
    .tip = O Farsight lembra o terreno que um servidor mandou, para ver mais longe.
    .after = O terreno lembrado some. O Farsight vai lembrá-lo de novo quando você jogar lá.
space-what-essential =
    .tip = Arquivos do mod Essential: principalmente o que ele baixou, mas ali também fica o login dele nas contas. O Modivi não mexe neles.
space-what-block-log = Registro de blocos alterados
    .tip = O Ledger anota quem colocou ou quebrou cada bloco, para poder desfazer. O registro não volta sozinho.
space-what-other =
    .tip = O Modivi não conhece esta pasta. Dá para ver quanto ela ocupa; o que tem dentro, é melhor você mesmo olhar.
space-what-loose = Arquivos na pasta do jogo
    .tip = As opções do jogo (options.txt), a lista de servidores e outros arquivos soltos na pasta do jogo.
space-what-terrain = Terreno: { $dim }
    .tip = Blocos, criaturas e construções. Isso é o próprio mundo.
space-what-players = Jogadores
    .tip = Itens, progressos e estatísticas dos jogadores deste mundo.
space-what-world-data = Dados do mundo
    .tip = Mapas, invasões, dados de mods e outras coisas que o mundo guarda sobre si.
space-what-datapacks = Pacotes de dados
    .tip = Os pacotes de dados deste mundo.
space-what-world-rest = O resto
    .tip = Os outros arquivos do mundo: a imagem, as configurações e pastas de mods.
space-after-leftover = O mod que precisava disso não está no jogo. Se você instalar de novo, ele cria isso de novo.
space-dim-overworld = Superfície
space-dim-nether = Nether
space-dim-end = O End
space-in-world = no mundo “{ $name }”
space-in-world-full = { $what } no mundo “{ $name }”
space-world-open = Detalhes
    .tip = Abrir a janela do mundo: o que ocupa espaço nele e o que dá para liberar

space-free-title = Dá para liberar
space-free-hint = Só o que é recriado sozinho, o que mods removidos deixaram e o que é antigo. Marque o que tirar.
space-free-button = Liberar { $size }
space-free-none = Não há nada para liberar: nem caches que são recriados sozinhos, nem sobras de mods removidos, nem arquivos antigos.

space-ask = Apagar { $size } para sempre?
    .text = Isso não vai para “{ history-title }”: não dá para desfazer.
space-ask-go = { common-delete-forever }
space-ask-wait = Espere alguns segundos e veja o que vai embora
space-ask-game = Primeiro feche o jogo
    .text = Enquanto o jogo está aberto, esses arquivos estão em uso. O botão libera quando o jogo fechar.
space-ask-setting = Mudar uma configuração do { $name }?
    .text = O arquivo de configurações antigo fica em “{ history-title }”: dá para recuperar.
    .ok = Mudar
space-ask-row = { $setting }: { $then }
space-ask-was = Agora: { $was }
space-freed = Liberado { $size }
space-locked = Não foi possível apagar: os arquivos estão em uso. Feche o jogo e tente de novo.
space-not-batch = Isso não é uma cópia de “{ history-title }”: não vou apagar.

space-hint-land = { $name } cria terreno novo até { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } ao redor do jogador. O terreno desses mundos já ocupa { $size }.
    .more = O próprio mod diz isso nas configurações dele: por isso os arquivos do mundo crescem. O terreno que já foi criado fica, não importa o que você escolher.
space-hint-store = { $name } guarda uma reserva de terreno distante sem limite: { $size } agora.
    .more = O mod diz que essa reserva pode ficar do tamanho do próprio mundo. É terreno distante já pronto: dá para apagar acima, e o mod prepara de novo.
space-hint-store-cap = { $name } guarda uma reserva de terreno distante de até { $cap }: { $size } agora.
space-hint-gen = { $name } constrói a imagem distante do Voxy até { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } ao redor do jogador. A imagem do Voxy em todos os mundos já ocupa { $size }.
    .more = Para isso ele não cria [chunks](term-chunk) do mundo, quem diz é o próprio mod: só a pasta do Voxy cresce.
    .ticket = Ele a constrói pelos [chunks](term-chunk) normais do jogo, mas não os salva no mundo: só cresce a pasta do Voxy.
space-hint-detail = { $name } constrói um anel detalhado de terreno distante com { $chunks } { $chunks ->
        [one] chunk
       *[other] chunks
    } de largura. A imagem do Voxy em todos os mundos já ocupa { $size }.
    .more = O mod diz que um anel assim pode ocupar alguns gigabytes a cada 100 [chunks](term-chunk) de largura.
space-hint-set = Definir: { $value }
space-hint-tune = Abrir as configurações do mod
    .tip = Achar esta configuração entre todas as configurações do mod
space-hint-file = Mostrar o arquivo de configurações
space-value-chunks = { $n } { $n ->
        [one] chunk
       *[other] chunks
    }
space-value-land-off = Não criar
space-value-store-off = Desativar a reserva
space-value-gen-off = Não construir
space-value-ring-off = Sem anel
space-value-unlimited = Sem limite
space-value-cap = Até { $size }
space-gb = { $n } GB
space-value-now = { $value }, agora
space-about-now = É assim agora.
space-about-land-off = Nenhum terreno novo será criado. Ao longe, { $name } mostrará só o terreno que já existe no mundo.
space-about-land = O terreno será criado até { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ao redor, ou seja, { $blocks } { $blocks ->
        [one] bloco
       *[other] blocos
    } para cada lado.
space-about-gen = A imagem será construída até { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ao redor, ou seja, { $blocks } { $blocks ->
        [one] bloco
       *[other] blocos
    } para cada lado.
space-about-less = Uma área { $k } { $k ->
        [one] vez
       *[other] vezes
    } menor do que agora: vai ocupar menos espaço.
space-about-more = Uma área { $k } { $k ->
        [one] vez
       *[other] vezes
    } maior do que agora: vai ocupar mais espaço.
space-about-bit-less = Uma área um pouco menor do que agora.
space-about-bit-more = Uma área um pouco maior do que agora.
space-about-voxy-same = Até onde o Voxy desenha.
space-about-voxy-far = O Voxy desenha só até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }: o que fica mais longe ocupa espaço, mas não será visto.
space-about-default = É assim que o próprio mod define quando acabou de ser instalado.
space-about-gen-off = O Voxygen não vai construir nada. Ao longe só haverá o que você mesmo viu.
space-about-gen-off-vss = O Voxygen não vai construir nada. Ao longe haverá o que você mesmo viu e o que { $name } enviou.
space-about-store-off = O mod vai parar de guardar a reserva e vai preparar o terreno distante de novo a cada vez. A reserva que já foi feita fica no disco até você apagar.
space-about-unlimited = A reserva cresce sem limite: o mod diz que ela pode ficar do tamanho do próprio mundo.
space-about-cap = O mod vai manter pronto no máximo { $size } de terreno distante e preparar o resto de novo quando precisar. Isso é trabalho extra para o computador.
space-about-cap-slow = O mod tira o que sobra aos poucos, não de uma vez. Para liberar o espaço na hora, apague a reserva acima: o mod prepara de novo, mas já não maior do que isso.
space-about-detail-off = Sem anel detalhado: logo depois do raio começa o horizonte grosseiro.
space-about-detail = Um anel detalhado com { $n } { $n ->
        [one] chunk
       *[other] chunks
    } de largura.
space-about-narrower = Ele é mais estreito do que agora: vai ocupar menos espaço.
space-about-wider = Ele é mais largo do que agora: vai ocupar mais espaço.
space-knob-land = Raio de { $name }
space-knob-store = Reserva de { $name }
space-knob-gen = Raio de { $name }
space-knob-detail = Anel detalhado de { $name }
space-far-title = Como funciona o terreno distante
space-far-you = Você
space-far-view = A distância de renderização normal do jogo
    .line = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. É o mundo de verdade, o próprio jogo o desenha.
space-far-voxy = A imagem distante do Voxy
    .line = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. É só uma imagem: o mundo em si não muda.
space-far-vss-make = { $name } cria terreno de verdade
    .line = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. São chunks novos do mundo: os arquivos dele crescem por causa deles.
space-far-vss-send = { $name } envia terreno distante
    .line = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, só o terreno que já existe no mundo.
space-far-gen = { $name } constrói uma imagem para o Voxy
    .line = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }. Para isso, nenhum chunk do mundo é criado.
    .ticket = Até { $n } { $n ->
        [one] chunk
       *[other] chunks
    }, pelos chunks normais, mas eles não são salvos no mundo.
space-far-scale = Os círculos não estão em escala: senão a distância de renderização normal seria um ponto.
space-why-title = O que são estes arquivos e o que acontece se você apagá-los
space-why-land = O terreno do mundo — { $size }
    .what = É o mundo em si: tudo o que você viu e construiu.
    .vss = { $name } também acrescenta aqui o terreno novo que cria ao longe, até { $n } { $n ->
        [one] chunk
       *[other] chunks
    } ao redor.
    .after = O Modivi não sugere apagar isso: é seu.
space-why-voxy = A imagem distante do Voxy — { $size }
    .what = Uma imagem do mundo ao longe, para ver longe. O mundo em si não muda nela.
    .after = Se você apagar, o mundo continua como estava. Perto de você, o Voxy constrói a imagem de novo enquanto você joga.
    .vss = Para { $name } enviar o terreno distante de novo, nas configurações dele (nas configurações de gráficos) há um botão “Re-download Terrain”.
    .gen = { $name } constrói a parte dele de novo sozinho: o Modivi também tira a lista do que ele já construiu.
space-why-store = Reserva de { $name } — { $size }
    .what = Terreno distante já pronto, para enviar ao Voxy mais rápido. O mundo em si não muda por causa dela.
    .after = Se você apagar, o mundo e a imagem do Voxy continuam como estavam. O mod prepara a reserva de novo quando voltar a enviar terreno.
space-why-dh = Distant Horizons — { $size }
    .what = Uma imagem do mundo ao longe para o Distant Horizons. O mundo em si não muda nela.
    .after = Se você apagar, o mundo continua como estava, e o Distant Horizons constrói a imagem de novo.
space-why-trim = O aparo e estes arquivos
    .text = O aparo tira só os chunks do mundo onde quase ninguém andou. As imagens distantes e as reservas dos mods são arquivos separados: o aparo não mexe neles, e tudo ao longe continua visível.
    .vss = Mas o terreno que { $name } criou são chunks de verdade: o aparo pode tirá-los, e o mod os cria de novo enquanto a criação estiver ativada e o raio for o mesmo. Por isso, primeiro diminua o raio acima.

space-home = Dá para liberar { $size }: caches de mods e arquivos antigos.

space-big = Os maiores mods e pacotes
    .hint = Se algum não for necessário, abra e clique em “{ pages-remove }”.

space-others = Outros launchers
    .about = Os jogos deles ficam nas próprias pastas. Para ver um jogo em detalhes, abra-o aqui.
space-others-shared = Arquivos em comum: versões do jogo, bibliotecas, Java
space-others-shown = aberto agora
space-others-open = Abrir
    .tip = Mostrar este jogo no Modivi
space-official = Launcher oficial

space-world-total = O mundo ocupa { $size }
space-world-caches = disso, caches de mods — { $size }
space-what-downloads = Downloads não terminados
    .tip = Pedaços de arquivos cujo download caiu. Se tentar de novo, o Modivi continua a partir deles.
    .after = Se esse download for tentado de novo, ele começa do início.
