# Textos de src/launcher/quiz.rs e quiz_view.rs. As notas estão no arquivo russo.

quiz-title = Escolher mods
quiz-about = Algumas perguntas, e o Modivi escolhe mods do jeito que você joga. Ele instala só o que ainda não tem.
quiz-step = Passo { $n } de 2: { $name }
quiz-step-loader = Carregador
quiz-step-wishes = O que você quer no jogo
quiz-next = Avançar

quiz-loader-question = Qual carregador de mods instalar?
quiz-loader-about = O carregador é o que faz os mods funcionarem. Cada mod é feito para o seu carregador, então a escolha decide quais mods você pode instalar.
quiz-mod-first = “{ $name }” precisa de um carregador de mods, e este jogo ainda não tem. Instale o carregador aqui e depois volte a “{ main-nav-catalog }” para pegar o mod.
quiz-recommended = Recomendado
quiz-count = Mods para o Minecraft { $mc } no Modrinth: { $count }.
quiz-count-most = A maior quantidade de mods para o Minecraft { $mc } no Modrinth: { $count }.
quiz-site = Site { $site }
quiz-fabric-first = Para as versões novas do jogo costuma sair primeiro: no dia do lançamento ou antes.
quiz-fabric-modivi = O Modivi instala ele sozinho, junto com o Fabric API, e remove do mesmo jeito: em um único registro em “{ history-title }”.
quiz-fabric-guide = Como instalar e onde procurar mods
quiz-neoforge-old = O NeoForge tem mais mods para o Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Muitos mods grandes de tecnologia e magia são feitos para ele e para o Forge: Create, Mekanism, Applied Energistics 2. Para as versões novas do jogo eles costumam sair mais tarde.
quiz-neoforge-how = É instalado pelo próprio instalador, no site do NeoForge. Quando estiver instalado, o Modivi percebe e volta a estas perguntas.
quiz-quilt = Uma ramificação do Fabric: roda a maioria dos mods do Fabric, e os mods pegam dele o Fabric API. O carregador está em beta desde 2022; o Quilt encerrou a própria biblioteca, QSL, em dezembro de 2025. O Modivi instala ele sozinho.
quiz-forge = O carregador do qual o NeoForge se separou em 2023. Serve principalmente para modpacks antigos. É instalado pelo próprio instalador, no site dele.
quiz-forge-old = O Forge tem mais mods para o Minecraft 1.20.1: { $count }.
quiz-more-loaders = Mais dois carregadores: Quilt e Forge
quiz-no-numbers = Agora não dá para saber quantos mods cada um tem: o Modrinth não respondeu.
quiz-loader-bar = Carregador: { $loader }

quiz-with = Vai jogar com outras pessoas?
    .hint = Se for só em Um jogador, não marque nada.
quiz-host = Meu mundo para amigos
    .text = No jogo é o botão “Abrir em LAN”: os amigos entram pelo Wi-Fi perto ou pela internet.
quiz-server = Em um servidor
    .text = Um servidor do “Multijogador”. Alguns mods só funcionam lá se o servidor também tiver.
quiz-what = O que adicionar?
    .hint = Dá para escolher vários.
quiz-faster = Mais rápido
    .text = Mais quadros, um jogo mais suave.
quiz-prettier = Mais bonito
    .text = Shaders: luz, sombras, água e céu.
quiz-handier = Mais prático
    .text = Mapa, receitas, dicas, inventário.
quiz-new = Coisas novas no jogo
    .text = Criaturas, blocos, aventuras. Seus mundos vão passar a depender desses mods.

quiz-list = O que vou instalar
quiz-group = { $wish }: { $n } de { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } de { $all }
quiz-group-none = { $wish }: nada para instalar
quiz-looking = Vendo o que saiu para o Minecraft { $mc }…
quiz-looking-new = Vendo qual versão do jogo serve e o que saiu para ela…
quiz-other-game = Não existe { $loader } com Fabric API para o Minecraft { $shown }, então vou instalar para o Minecraft { $mc }.
quiz-failed = Não deu para perguntar ao Modrinth: { $error }
quiz-is-off = Já tem, mas está desligado: vou ligar
quiz-taken = Já tem: { $name }
quiz-refused = Não combina com “{ $name }”
quiz-not-out = Ainda não saiu para { $mc }
quiz-unasked = Não deu para saber pelo Modrinth
quiz-needs-shaders = Precisa do Iris: sem ele o shader não aparece
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = O que é “{ $name }”: descrição e imagens
quiz-none-out = Os mods deste conjunto ainda não saíram para { $loader } { $mc }.
quiz-speed-page = O que mais dá para fazer: “{ speed-title }”
quiz-already = Já tem: { $names }
quiz-who-host = só com você
    .tip = Os amigos não precisam instalar: eles entram sem esse mod.
quiz-who-all = todos precisam
    .tip = Só funciona quando todos que jogam juntos têm, e o servidor também.
quiz-server-about = Mods de velocidade, mapa e receitas são aceitos em qualquer servidor. Mods com blocos novos precisam ser os mesmos do servidor — a verificação do servidor mostra quais.
quiz-new-about = Existem milhares de mods assim, e é melhor escolher você mesmo. Em “{ main-nav-catalog }” há as seções “{ ui-category-adventure }”, “{ ui-category-mobs }”, “{ ui-category-worldgen }” e “{ ui-category-decoration }”.
quiz-new-find = Abrir “{ main-nav-catalog }”
quiz-api = E o Fabric API, a base de que quase todos os mods do Fabric precisam.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Base
quiz-api-row = Quase todos os mods do Fabric precisam dela: sem ela, muitos não abrem.
quiz-nothing-asked = Marque o que você quer no jogo.

quiz-mod-iris = Mostra shaders e funciona junto com o Sodium.
quiz-mod-oculus = Mostra shaders em um jogo com Forge.
quiz-mod-complementary = Um shader: luz suave, sombras, água e nuvens. Já vem ligado; dá para desligar na lista “{ pages-tab-shaders }”.
quiz-mod-lights = A tocha na mão ilumina em volta, não só a colocada.
quiz-mod-minimap = Um mapa pequeno no canto da tela.
quiz-mod-worldmap = Um mapa grande de tudo o que você já explorou.
quiz-mod-jei = Receitas de todos os itens: o que se fabrica com o quê.
quiz-mod-jade = Uma dica no alto da tela: que bloco ou criatura está na sua frente.
quiz-mod-appleskin = Mostra o quanto a comida sacia.
quiz-mod-mousetweaks = Mover itens no inventário mais rápido, com o mouse e a rodinha.
quiz-mod-zoomify = Aproximar como numa luneta, com uma tecla.
quiz-mod-e4mc = Dá ao seu mundo um endereço pelo qual os amigos entram pela internet, sem configurar o roteador. A conexão passa pelos servidores do autor do mod.
quiz-mod-voice = Voz com quem joga no seu mundo. Funciona em um mundo aberto em LAN pelo Wi-Fi perto; a voz não passa pelo e4mc. Não vem marcado: marque se quiser falar por voz.
quiz-server-jei = Em um servidor, as receitas só aparecem se o JEI também estiver instalado lá.
quiz-server-minimap = Alguns servidores não permitem mostrar outros jogadores e criaturas no mapa.

quiz-bar-first = Primeiro instale o { $loader }
quiz-by-hand = Baixe o instalador do site do { $loader }, abra, escolha { common-install-client } e confirme. O instalador é um arquivo .jar; se ele não abrir, o computador não tem Java, e aí é mais fácil escolher o Fabric. Quando o carregador estiver instalado, o Modivi percebe e abre esta lista.
quiz-pick-fabric = Escolher o Fabric

quiz-bar = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } para { $loader } e Minecraft { $mc }
quiz-install = Instalar { $n } { $n ->
        [one] mod
       *[other] mods
    }
    .tip = Tudo entra como um único registro em “{ history-title }”, e volta do mesmo jeito.
quiz-bar-none = Tudo o que foi marcado já tem
quiz-see-list = Ver a lista

quiz-after = Depois de instalar
    .catalog = Encontrar mais mods
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Os mods destes conjuntos não adicionam blocos nem itens novos, então seus mundos não dependem deles: qualquer um pode ser desligado depois. E se algo não agradar, tudo volta em “{ history-title }”.
quiz-ask-check = Se esses mods forem instalados, o jogo pode não abrir

quiz-other-no-loader = Esta instância não tem carregador de mods. Quem instala é o { $launcher }: nas configurações desta instância ou em uma instância nova com Fabric. Quando o carregador estiver lá, volte aqui e o Modivi escolhe os mods.
quiz-has-loader = Carregador: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = Quem muda o carregador é o { $launcher }, nas configurações da instância.

quiz-offer = Escolher mais mods?
    .text = Algumas perguntas, e o Modivi sugere mods de velocidade, visual, praticidade e para jogar com amigos. Ele instala só o que ainda não tem.
    .later = Agora não
    .never = Não perguntar mais

quiz-ask-new = Começar a jogar com mods?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Instalar { $n } { $n ->
        [one] mod
       *[other] mods
    }?
quiz-ok = Instalar
quiz-ask-what = O Modivi vai instalar o { $loader } { $version } para o Minecraft { $mc } e adicionar ao launcher a instalação “{ $name }”. O launcher vai escolhê-la sozinho.
quiz-ask-download = O próprio jogo { $mc } o launcher baixa quando você clicar em “{ starter-play }” nele, por isso a primeira vez demora mais que o normal.
quiz-ask-close = Antes disso, feche o launcher do Minecraft: um launcher aberto não vê a instalação nova.
quiz-ask-open = O launcher do Minecraft está aberto agora. Feche e depois clique em “{ quiz-ok }”.
quiz-mod-menu = Um botão “Mods” no menu do jogo, com todos os mods e suas configurações.
