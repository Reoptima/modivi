# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = O cliente é o jogo Minecraft no computador de um jogador, com o qual ele entra no servidor. Aqui é o seu jogo no Modivi.
term-client-pack = O modpack do cliente são os mods que os jogadores instalam para entrar no servidor: tudo de que o servidor precisa e mods do lado do cliente para dar mais conforto. Aqui são os mods do seu jogo.
term-client-mod = Um mod do lado do cliente só funciona no jogo do jogador: interface, minimapa, shaders, ganho de desempenho. O servidor não precisa dele: alguns carregadores de mods o ignoram ali, e com outros ele pode impedir o servidor de iniciar.
term-server-mod = Um mod do lado do servidor só funciona no servidor: backups, permissões dos jogadores, proteção de construções. Os jogadores não precisam instalá-lo.
term-side = O lado de um mod é o lugar onde ele funciona: no cliente, no servidor ou nos dois. Quem informa é o autor do mod, no Modrinth ou no próprio arquivo do mod.
term-loader = O carregador de mods é o programa que executa os mods: Fabric, Quilt, Forge ou NeoForge. Mods de um carregador não funcionam em outro, por isso o servidor e o cliente precisam ter o mesmo.
term-eula = A EULA é o contrato de licença do Minecraft (Mojang): as regras para todos que executam o jogo e um servidor. Enquanto ela não for aceita, o servidor não inicia.
term-address = O endereço do servidor neste computador. 127.0.0.1 é este mesmo computador, e o número depois dos dois-pontos é a porta: é por ela que os jogadores entram no servidor. A porta comum do Minecraft é a 25565.
term-properties = server.properties guarda as propriedades do servidor: o arquivo principal de configuração dele. Ali ficam o modo de jogo, a dificuldade, quantos jogadores podem entrar e a porta. O servidor cria esse arquivo na primeira vez que inicia.
term-java = O Java é o programa em que o Minecraft roda no computador. As versões novas do jogo pedem um Java novo; o launcher do Minecraft instala o certo sozinho.
term-ram = A memória RAM é a memória do computador onde os programas abertos trabalham. Quando ela falta, os programas ficam lentos ou fecham.
term-game-memory = A memória do jogo é quanta memória RAM do computador o jogo pode usar. Ela é definida no launcher. Pouca: o jogo trava e fecha; demais: o computador inteiro fica lento.
term-jvm-args = Os argumentos da JVM são uma linha de configurações do Java na instalação do launcher do Minecraft. O número depois de -Xmx diz quanta memória o jogo pode usar: -Xmx6G são 6 GB.
term-port = A porta é o número de uma “entrada” do computador por onde o jogo se conecta ao servidor. Ela aparece no endereço, depois dos dois-pontos. A porta comum do Minecraft é a 25565.
term-chunk = Um chunk é um pedaço do mundo de 16 × 16 blocos. O jogo cria, guarda e mostra o mundo em chunks; a distância de renderização também é contada em chunks.
term-datapack = Um pacote de dados é um conjunto de dados para um mundo: receitas, construções, regras novas. Geralmente fica na pasta do mundo e só funciona nele.
term-no-spawn = Um monstro não nasce onde há luz de tochas e outros blocos; em vidro, folhas, gelo, laje inferior, caminho de terra ou terra arada; onde há menos de dois blocos de altura; na água e em trilhos; a menos de 24 blocos do ponto de nascimento do mundo; nos biomas “Campos de cogumelos” e “Profundezas sombrias”. Os monstros também não nascem a menos de 24 blocos de um jogador. Uma aranha precisa de um bloco de altura, mas de mais largura, e um enderman de três blocos: a camada não marca esses lugares. Slimes e afogados têm suas próprias regras.
term-portal-search = Onde o jogo procura um portal: um quadrado ao redor do ponto de que ele precisa do outro lado, 16 blocos para cada lado no Nether e 128 na Superfície, em qualquer altura. O jogo pega o portal mais próximo ali, e se não houver nenhum, constrói um novo ao lado do ponto.
term-portal-one-way = Um portal de mão única leva a um portal cuja volta não leva a ele, mas a um terceiro. O jogo não guarda pares: a cada passagem, ele procura de novo o portal mais próximo do outro lado.
term-fresh = Uma versão recém-lançada costuma ter mais erros: pouca gente já testou. O autor geralmente corrige rápido, então é melhor esperar um ou dois dias.
