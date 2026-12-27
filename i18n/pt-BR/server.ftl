server-title = Verificar um servidor

server-about = Eu pergunto aos servidores da sua lista no jogo (“Multijogador”) e ao que você digitar pelo endereço, do mesmo jeito que o próprio jogo pergunta. E só enquanto esta janela está aberta.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Endereço do servidor
    .hint = Endereço do servidor: play.example.org ou 192.168.1.5
    .check = Verificar

server-empty = Ainda não há servidores no jogo.

server-empty-how = Digite um endereço acima ou adicione o servidor no próprio jogo: clique em “Multijogador” e depois em “Adicionar servidor”. Em seguida, clique aqui em “{ common-check-again }”.

server-asking = Perguntando ao servidor…

server-again = { common-check-again }
    .tip = Perguntar de novo a todos os servidores. Também leio a lista de servidores outra vez.

server-verdict-in = Vai deixar entrar

server-verdict-version = A versão serve

server-verdict-maybe = Pode não deixar entrar

server-verdict-out = Não vai deixar entrar

server-verdict-gone = Não responde

server-no-name = Esse endereço não existe. Veja se ele está escrito certo no jogo.

server-closed = O servidor não responde: está desligado, ou o endereço ou a [porta](term-port) são outros.

server-silent = Tem alguma coisa nesse endereço, mas não responde como um servidor de Minecraft.

server-same-game = Mesma versão do jogo: { $version }.
    .named = Mesma versão do jogo: { $version } ({ $server }).

server-other-game = O servidor está na versão { $theirs } e você, na { $mine }. O jogo vai dizer “Versão incompatível!”: você precisa da mesma versão do servidor.
    .unnamed = O servidor está em outra versão do jogo e você, na { $mine }. O jogo vai dizer “Versão incompatível!”: você precisa da mesma versão do servidor.

server-players = Jogando: { $online } de { $max }.
    .only = Jogando: { $online }.
    .hidden = O servidor não diz quantos estão jogando.

server-players-names = Jogando: { $online } de { $max } — { $names }.
    .only = Jogando: { $online } — { $names }.

server-full = O servidor está cheio: vai deixar você entrar quando alguém sair.

server-other-loader = O servidor tem mods para { $theirs } e você tem { $mine }: com esses mods não dá para entrar.

server-mods-none = O servidor não tem mods que o jogo também precise.

server-mods-same = Você tem todos os mods do servidor, nas mesmas versões ({ $n }).

server-mods-missing = Faltam a você mods que o servidor tem ({ $n }): { $names }.

server-get = Instalar o que falta ({ $n })
    .tip = Vou achar esses mods no Modrinth, na mesma versão do servidor, e perguntar o que instalar.

server-get-looking = Procurando no Modrinth…
server-refused = Da última vez o servidor não deixou você entrar: { $n ->
        [one] faltou { $n } mod
       *[other] faltaram { $n } mods
    }
server-refused-get = Instalar
    .tip = Procurar esses mods no Modrinth para o seu jogo e perguntar o que instalar

server-mod-other = { $name }: no servidor { $theirs }, com você { $ours }.

server-mod-versions = Outras versões
    .tip = Todas as versões deste mod: você pode instalar a do servidor.

server-mods-cut = O servidor não mandou a lista inteira de mods: ela é longa demais. Verifiquei o que chegou.

server-neoforge = O servidor usa NeoForge: ele não diz antes quais mods tem. Verifiquei só a versão do jogo. A lista de mods costuma estar no site do servidor ou com o dono dele.

server-no-mods = O servidor não diz quais mods tem: é assim com servidores comuns e servidores Fabric. Verifiquei só a versão do jogo. A lista de mods costuma estar no site do servidor ou com o dono dele.

server-ms = Resposta: { $ms } ms

server-get-title = Instalar mods para o servidor “{ $server }”?
    .ok = Instalar

server-get-note = Pego mods só do Modrinth e confiro cada arquivo.

server-group-same = Você não tem — baixar do Modrinth a mesma versão do servidor

server-group-near = O Modrinth não tem essa versão — instalar outra? Com ela, o servidor pode não deixar você entrar.
server-group-newest = Faltaram para o servidor: a versão mais nova para o seu jogo

server-get-line = { $name } { $version }

server-near-line = { $name }: no servidor { $theirs }, no Modrinth tem { $ours }

server-get-not-found = Não encontrados no Modrinth para o seu jogo ({ $n }): { $names }. Pergunte ao dono do servidor onde pegá-los: muitos servidores têm o próprio arquivo de modpack. Se agora você estiver sem internet, tente mais tarde.

server-get-none = Não encontrei esses mods no Modrinth para o seu jogo. Peça ao dono do servidor o arquivo do modpack.
