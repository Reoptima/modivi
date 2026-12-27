sharing-title = Compartilhar modpack
sharing-about = Passe seu modpack como arquivo, imagem ou pelo Wi-Fi, ou pegue o de outra pessoa.

sharing-give = Dar o meu

sharing-take = Pegar o de alguém

sharing-picture = Imagem do modpack

sharing-picture-hint = O jeito mais fácil: eu copio uma imagem e você cola no chat. Quem receber só precisa copiar a imagem e apertar “{ sharing-take-paste }” ou { $keys } no Modivi. Na imagem só entra o que está no Modrinth.

sharing-picture-make = Fazer a imagem

sharing-wifi = Por Wi-Fi, para um computador por perto

sharing-wifi-hint = Se os dois computadores estão na mesma rede Wi-Fi. Vai tudo, até os mods que não são do Modrinth. No outro computador, é só abrir “Pegar o de alguém” e “Por Wi-Fi”.

sharing-wifi-start = Compartilhar por Wi-Fi

sharing-file = Arquivo do modpack

sharing-file-hint = Quem receber este arquivo só precisa escolhê-lo no Modivi, em “{ sharing-take }”, ou arrastá-lo para a janela — e terá os mesmos mods, pacotes de recursos e shaders. O arquivo também abre no Prism e no Modrinth App.

sharing-save = Salvar tudo em “Downloads”

sharing-pick = Escolher o que incluir…
    .tip = Tire o que você não quer compartilhar, ou pegue só o que precisa

sharing-list = Lista em texto

sharing-list-hint = Nomes e links — para mandar no chat.

sharing-copy = Copiar a lista

sharing-copied = Lista copiada — cole no chat

sharing-server = Mods para o servidor

sharing-server-hint = Vou colocar numa pasta à parte só o que o servidor precisa (sem minimapas, shaders e outras coisas “para os olhos”) e escrever qual Fabric instalar lá.

sharing-server-make = Preparar mods para o servidor
sharing-server-own = O servidor está neste computador? Abra “{ own_server-title }”
    .tip = Lá o Modivi mesmo compara os mods do servidor com os seus e arruma

sharing-server-done = Mods para o servidor prontos: { $folder }

sharing-server-failed = Não foi possível preparar os mods para o servidor: { $error }

sharing-take-wifi = Por Wi-Fi

sharing-take-wifi-hint = Se o computador com o modpack está por perto, na mesma rede Wi-Fi, e lá já clicaram em “Compartilhar por Wi-Fi”.

sharing-take-wifi-find = Procurar modpacks por perto

sharing-take-picture = Por imagem

sharing-take-picture-hint = Copie a imagem do modpack no chat e aperte “{ sharing-take-paste }” (ou { $keys }). Uma imagem salva em arquivo: escolha com o botão ou arraste para esta janela.
# The buttons of the card «Картинкой»: the clipboard as Ctrl+V, and a picture in a file.
sharing-take-paste = Colar imagem
    .tip = Vou pegar a imagem que você copiou, como no { $keys }, e mostrar o que tem neste modpack.
sharing-take-picture-choose = Escolher imagem…

sharing-take-file = Por arquivo

sharing-take-file-hint = Escolha o arquivo do modpack (.mrpack) com o botão ou arraste para esta janela. Primeiro eu mostro o que vai mudar e só depois pergunto.
sharing-take-file-choose = Escolher arquivo do modpack…
# The tip of the buttons that pick a file: they open the system's window for files.
sharing-take-where = Abre uma janela para escolher um arquivo, já em “Downloads”. Dá para escolher em qualquer outra pasta também.

sharing-pack-saving = Salvando o modpack…

sharing-pack-saved = Modpack salvo: { $file }

sharing-pack-failed = Não foi possível salvar o modpack: { $error }

sharing-picture-name = Modpack para Minecraft { $mc }

sharing-picture-mods = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }

sharing-picture-packs = { $n ->
        [one] { $n } pacote de recursos
       *[other] { $n } pacotes de recursos
    }

sharing-picture-shaders = { $n ->
        [one] { $n } shader
       *[other] { $n } shaders
    }

sharing-picture-how = Copie esta imagem e aperte “{ sharing-take-paste }” ou { $keys } no Modivi — e você terá o mesmo modpack.

sharing-picture-left = { $n ->
        [1] Não coube na imagem porque não está no Modrinth: { $names }. Um arquivo assim só pode ir num arquivo de modpack.
       *[other] Não couberam na imagem porque não estão no Modrinth ({ $n }): { $names }. Arquivos assim só podem ir num arquivo de modpack.
    }

sharing-picture-copy = Copiar a imagem

sharing-picture-save = Salvar em “Downloads”

sharing-picture-copied = Imagem copiada — cole no chat ({ $keys })

sharing-picture-saved = Imagem salva: { $file }

sharing-picture-save-failed = Não foi possível salvar a imagem: { $error }

sharing-picture-too-big = Não foi possível fazer a imagem: tantos arquivos não cabem em uma só. É melhor salvar um arquivo de modpack.

sharing-picture-empty = Não foi possível fazer a imagem: nenhum dos arquivos escolhidos está no Modrinth.

sharing-give-title = Compartilhando por Wi-Fi

sharing-give-code = Código do modpack

sharing-give-how = No outro computador, abra o Modivi e depois “{ main-nav-more }”, “{ sharing-title }”, a aba “{ sharing-take }” e “{ sharing-take-wifi }”. Este modpack vai estar lá com o código { $code }.

sharing-give-waiting = Esperando alguém pegar o modpack…

sharing-give-served = Arquivos enviados: { $n } ({ $size }).

sharing-give-firewall = { $os ->
    [windows] O Windows pode perguntar se o Modivi pode usar a rede. Clique em “{ $allow }”, senão os outros computadores não vão te ver.
    [macos] O macOS pode perguntar se o Modivi pode aceitar conexões de entrada. Permita, senão os outros computadores não vão te ver.
   *[other] Se o computador tiver um firewall ativado, permita nele as conexões de entrada do Modivi, senão os outros computadores não vão te ver.
}
sharing-allow-access = Permitir acesso
sharing-cancel = Cancelar

sharing-give-trouble = Os outros computadores não te veem?

sharing-give-trouble-text = { $os ->
    [windows] Confira se vocês estão na mesma rede Wi-Fi e se ela não é de convidados. Se o Windows perguntou sobre a rede e clicaram em “{ $cancel }”, permita a rede para o Modivi nas configurações do Windows: encontre o Modivi na lista e marque as duas caixas. Para isso precisa de permissão de administrador neste computador.
    [macos] Confira se vocês estão na mesma rede Wi-Fi e se ela não é de convidados. Se o macOS perguntou sobre a rede e as conexões foram recusadas, permita-as para o Modivi nas configurações do firewall do macOS. Para isso precisa de permissão de administrador neste computador.
   *[other] Confira se vocês estão na mesma rede Wi-Fi e se ela não é de convidados. Se o computador tiver um firewall ativado (ufw ou firewalld, por exemplo), permita nele as conexões de entrada do Modivi.
}

sharing-give-settings = Abrir as configurações do Windows

sharing-give-stopped = O compartilhamento por Wi-Fi terminou: ninguém pegou o modpack em 15 minutos.

sharing-give-failed = Não foi possível começar a compartilhar por Wi-Fi: { $error }

sharing-give-resume-title = Você estava compartilhando um modpack por Wi-Fi

sharing-give-resume = O Modivi fechou enquanto você compartilhava um modpack. Compartilhar de novo para que dê para pegar tudo?

sharing-give-resume-ok = Compartilhar de novo

sharing-give-resume-no = Não precisa

sharing-take-title = Modpacks por perto

sharing-take-looking = Procurando modpacks na sua rede Wi-Fi…

sharing-take-none = Ninguém ainda. Confira:

sharing-take-none-shared = no outro computador clicaram em “Compartilhar por Wi-Fi” e aparece um código lá;

sharing-take-none-network = vocês estão na mesma rede Wi-Fi, e ela não é de convidados;

sharing-take-none-allowed = se lá perguntaram se o Modivi pode usar a rede, era preciso permitir.

sharing-take-found = Compare o código com a tela do outro computador e clique em “Pegar”.

sharing-take-other-game = Este modpack é para Minecraft { $theirs }, e você tem { $mine }.

sharing-take-get = Pegar

sharing-take-failed = Não foi possível pegar o modpack: { $why }

sharing-take-unreachable = o outro computador não responde. Talvez a janela de compartilhar já esteja fechada lá? Tente de novo.

sharing-take-cut = a conexão caiu. Tente de novo.

sharing-take-too-big = o modpack é grande demais.

sharing-take-listing = Recebendo a lista…

sharing-take-unfinished = Não terminado: um modpack por Wi-Fi, arquivos recebidos: { $done } de { $total }.

sharing-take-wrong = o arquivo “{ $file }” não chegou como a lista dizia.

sharing-get-from-friend = Os arquivos vão vir direto do outro computador — não precisa de internet para isso.

sharing-get-title = Pegando um modpack por Wi-Fi

sharing-get-step-list = Lista

sharing-get-step-files = Arquivos

sharing-get-step-put = Instalação

sharing-get-step-check = Verificação
# For a screen reader: a step done and the step going on now. $step: its name above.
sharing-get-step-done = { $step }: feito
sharing-get-step-now = { $step }: agora

sharing-get-files = Arquivos recebidos: { $done } de { $total } ({ $size } de { $all })

sharing-get-now = Agora: { $file }

sharing-get-waiting = Não dá para ver o outro computador agora. Espero até o compartilhamento por Wi-Fi abrir de novo lá — tudo o que chegou fica guardado.

sharing-get-later = Você pode fechar a janela e até o Modivi: na próxima vez eu continuo do mesmo ponto.

sharing-get-paused = Não terminado: arquivos recebidos: { $done } de { $total }. Continuar? No outro computador é preciso abrir o compartilhamento por Wi-Fi de novo.

sharing-get-putting = Colocando os arquivos no lugar…

sharing-get-done = Pronto! Todos os arquivos estão no lugar: { $n }.

sharing-get-missing = Arquivos fora do lugar: { $n } — { $names }. Você pode tentar de novo.

sharing-get-continue = Continuar

sharing-get-cancel = Cancelar tudo

sharing-pick-title = O que colocar no modpack

sharing-pick-hint = Tire a marca do que você não quer compartilhar — ou clique em “{ windows-untick-all }” e marque só o que precisa. O que os mods marcados precisam para abrir eu coloco sozinho.

sharing-pick-find = Procurar…

sharing-pick-mods = Mods ({ $n })

sharing-pick-libraries = Bibliotecas ({ $n })

sharing-pick-packs = Pacotes de recursos ({ $n })

sharing-pick-shaders = Shaders ({ $n })

sharing-pick-needed = necessário para “{ $name }”

sharing-pick-strange = não é do Modrinth: chega sem marca

sharing-pick-strange-picture = não é do Modrinth: não cabe em uma imagem

sharing-strangers = Não são do Modrinth: { $names }. { $n ->
    [one] Este mod chega sem marca, e quem o pegar decide se quer instalá-lo.
   *[other] Estes mods chegam sem marca, e quem os pegar decide se quer instalá-los.
}

sharing-pick-save = Salvar em “Downloads” ({ $n })

sharing-pick-picture = Fazer a imagem ({ $n })

sharing-pick-wifi = Compartilhar por Wi-Fi ({ $n })


sharing-import-failed = Não foi possível abrir o modpack: { $error }
# A file dropped or picked as a pack's picture that no picture can be read from: the error of «sharing-import-failed».
sharing-picture-unreadable = este arquivo não é uma imagem, ou não dá para abri-lo

sharing-import = Instalar o modpack “{ $name }”?
    .ok = Instalar
    .nothing = Não há nada para instalar: você já tem tudo o que está neste modpack.
    .pick = Marque o que quer pegar. Os seus mods que não estão no modpack ficam onde estão.

sharing-world-card-hint = Um só arquivo: seu mundo e os mods com que se jogou nele.

sharing-world-card-button = Escolher mundo

sharing-world-take = Um mundo com mods

sharing-world-take-hint = Escolha o arquivo do mundo (.mrpack ou .zip) com o botão ou arraste para esta janela. O mundo vai aparecer em “Um jogador” junto dos seus, e os seus mundos ficam como estão.
sharing-world-take-choose = Escolher arquivo do mundo…

sharing-world-import = Instalar o mundo “{ $world }” com seus mods?
    .alone = Instalar o mundo “{ $world }”?

sharing-way-why-game = O modpack é para “{ $theirs }” e você tem “{ $mine }”: por isso, uma instalação separada. Seu jogo e os mundos dele não mudam.
sharing-way-why-mods = “{ $game }” já tem mods próprios, e o modpack foi montado sem eles: por isso, uma instalação separada.
sharing-way-name = { $name } { $mc }
sharing-way-pick = Onde criar a pasta da nova instalação

sharing-get-blocked = Arquivos bloqueados pelo antivírus: { $n }. Não vou baixá-los de novo.

sharing-changed-pack = Se o modpack mudou, cancele a transferência e selecione-o novamente.
