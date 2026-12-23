net-link-report = Informar um erro
net-link-wiki = Wiki
net-link-donate = Apoiar o autor

net-gb = { $gb } GB
net-gb-tenths = { $whole },{ $tenth } GB

net-installed = Instalado: { $files }
net-dep-failed = {" "}(não foi possível instalar algo necessário — { $error })
net-from-fabric = { $name } (do site do Fabric)
net-already = Já está instalado
net-installed-unchecked = Instalado: { $name }. O antivírus não respondeu, então não deu para verificar este arquivo.
net-backed-up = Movido para o backup: { $name }
net-updated = Atualizado: { $name }, versão { $version }
net-disabled = Desativado: { $name }
net-enabled = Ativado: { $name }
net-restored = Voltou como estava: { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }
net-wrote = Configurações salvas: { $file }
net-loader-updated = { $loader } agora está na versão { $version }
net-launcher-switched = Launcher mudado para o Minecraft { $mc } ({ $loader } { $version })
net-memory-set = Agora o jogo pode usar até { $gb } GB de memória

net-failed = falha
net-loader-no-profile = { $loader } não enviou a descrição da versão
net-loader-by-hand = { $loader } só é instalado pelo instalador próprio, no site de { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Não deu para colocar { $loader } nesta versão: o arquivo dela não é feito como o do instalador, e não dá para saber o que pode ser mudado nele. Nada foi mudado nele. O instalador do site do { $loader } pode colocar uma versão comum ao lado.
net-no-launcher-profile = o launcher não tem um perfil com a versão { $version }
net-no-version = no Modrinth não há versão para { $loader } { $mc }
net-no-version-plain = no Modrinth não há versão para o jogo { $mc } sem mods
net-no-version-any = no Modrinth não há versão para o jogo { $mc }
net-no-files = esta versão não tem arquivos
net-odd-path = caminho estranho
net-suspicious-link = link suspeito: { $url }
net-odd-name = nome de arquivo estranho: { $file }
net-danger = o antivírus encontrou uma ameaça em “{ $file }”, então este mod não foi instalado
net-github-wait = o GitHub pede para esperar um minuto: houve buscas demais seguidas

net-read-enough = já foi lido o bastante
net-no-ranges = o servidor não entrega o arquivo em partes
net-before-start = antes do começo do arquivo
net-no-size = tamanho desconhecido
net-unreadable = não foi possível ler

net-file-failed = { $name }: { $why }
net-why-offline = a internet caiu. "Tentar de novo" continua de onde parou.
net-why-broke = a conexão caiu três vezes. "Tentar de novo" continua de onde parou.
net-why-broke-parts = a conexão caiu três vezes. “{ queue-parts }” continua de onde parou.
net-why-down = { $site } não está respondendo agora. Tente de novo em alguns minutos.
net-why-closed = { $site } não deixa entrar a partir desta rede.
net-why-gone = este arquivo não está mais no { $site }.
net-why-spoilt = o arquivo chegou danificado duas vezes.
net-why-full = não há espaço suficiente no disco.
net-why-denied = sem permissão para gravar na pasta do jogo.
net-why-locked = outro programa está usando o arquivo — provavelmente o jogo ou o launcher.
net-why-stopped = parado.
net-say-net = sem conexão com o { $site }. Confira a internet.
net-say-down = { $site } não está respondendo agora. Tente de novo em alguns minutos.
net-say-closed = { $site } não deixa entrar a partir desta rede.
net-say-busy = { $site } pede para esperar um minuto: pedidos demais seguidos.
net-say-old = { $site } não responde mais a esta versão do Modivi. Atualize o Modivi.
net-say-clock = não dá para confirmar que este é o { $site }: parece que o relógio do computador está errado. Hoje ele marca { $day }/{ $month }/{ $year }. Confira a data e a hora.
net-say-swapped = algo entre o Modivi e o { $site } está trocando a conexão: quase sempre um antivírus ou a rede da escola ou do trabalho. Tente em outra rede.
net-say-gone = { $site } não tem isso: talvez tenha sido tirado do ar.
net-say-odd = { $site } respondeu algo sem sentido. Tente de novo daqui a pouco.

net-install-made = O launcher do Minecraft tem uma nova instalação: "{ $name }"
net-install-there = A instalação "{ $name }" já está no launcher do Minecraft
net-install-removed = Instalação "{ $name }" removida: a pasta dela está nos backups do Modivi
net-install-gone = Não há instalação "{ $name }" no launcher do Minecraft
net-install-open = Primeiro feche o jogo da instalação "{ $name }"
net-install-made-in = O { $launcher } tem uma nova instalação: "{ $name }"
net-install-folder = A pasta "{ $path }" já está ocupada: dê outro nome à instalação
net-install-unsafe = O Modivi não vai tirar a pasta "{ $path }" inteira: ela não é a pasta de um só jogo. Remova a instalação no próprio launcher do Minecraft e organize a pasta você mesmo

net-settings-stale = As configurações em “{ $file }” mudaram. Deixei tudo como está. Abra as configurações novamente.

# Old queued settings write without the original fingerprint.
net-settings-legacy = A tarefa antiga não tem a versão original. Reabra as configurações e repita a alteração.
