

windows-undo = Desfazer
windows-tick-all = Marcar tudo
windows-untick-all = Desmarcar tudo

windows-toast-done = Pronto
windows-toast-done-n = Pronto: { $n } { $n ->
        [1] mudança
       *[other] mudanças
    }
windows-toast-failed = { $line } (total de mudanças: { $n })
windows-toast-cancel = Cancelar
windows-toast-undo-tip = Voltar como estava: os arquivos esperam no backup
windows-toast-hide = Esconder

windows-undo-title = Voltar como estava?
windows-undo-toast-note = O que apareceu depois desta mudança não será apagado — vai para o backup.

windows-news = O que há de novo:
windows-news-of = Novidades: { $name }
windows-news-fold = Novidades
windows-careful = Cuidado
windows-peek-waiting = Verificando se algo vai quebrar depois da atualização…
windows-peek-failed = Não foi possível verificar o que vai quebrar: { $error }
windows-peek-fine = Verifiquei: pelo que os próprios mods dizem, depois da atualização nada vai quebrar.
windows-peek-breaks = Está escrito nas próprias versões novas: com o que você tem instalado, o jogo não vai abrir.
windows-peek-after = Depois da atualização: { $problem }
windows-peek-update-too = Atualizar também “{ $name }”
windows-peek-hold = Por enquanto, não atualizar “{ $name }”
    .tip = Vou tirar a marca. Você atualiza mais tarde, quando saírem as versões certas dos outros mods
windows-peek-unread = Não foi possível ler todas as versões novas: { $errors }
windows-kept = Vou deixar como está ({ $n })
windows-close-launcher = Antes disso, feche o jogo e o launcher do Minecraft.
windows-close-game = O jogo está aberto agora: tudo entra quando você fechá-lo. Se algo der errado, dá para desfazer tudo em “{ history-title }”.
windows-back-anytime = Se algo der errado, dá para desfazer tudo em “{ history-title }”.
windows-close-server = Antes disso, pare o servidor. Se algo der errado, dá para desfazer tudo em “{ history-title }” deste servidor.
windows-ok-count = { $ok } ({ $n })
windows-strange = { $n ->
    [one] Instalar um mod que não é do Modrinth?
   *[other] Instalar mods que não são do Modrinth?
}
    .ok = Instalar
    .wait = Espere alguns segundos e leia o que está escrito aqui
    .text = Um mod é um programa: no jogo ele pode fazer no computador tudo o que qualquer programa faz. { $n ->
        [one] Este arquivo não é do Modrinth, e o Modivi não tem com o que verificá-lo:
       *[other] Estes arquivos não são do Modrinth, e o Modivi não tem com o que verificá-los:
    }
    .trust = { $n ->
        [one] Instale-o
       *[other] Instale-os
    } só se você confia em quem { $n ->
        [one] o enviou.
       *[other] os enviou.
    }
    .antivirus = Antes de instalar, o antivírus vai verificar cada arquivo.
    .antivirus-off = O antivírus está desligado ou não existe, então ele não consegue verificar os arquivos.
    .antivirus-none = Neste computador, o Modivi não consegue verificar arquivos com um antivírus.
windows-danger = { $n ->
    [one] O antivírus encontrou um mod perigoso
   *[other] O antivírus encontrou mods perigosos
}
    .text = { $n ->
        [one] O antivírus verificou um mod que não é do Modrinth e encontrou uma ameaça nele. O Modivi não o instalou:
       *[other] O antivírus verificou mods que não são do Modrinth e encontrou uma ameaça neles. O Modivi não os instalou:
    }
    .advice = É melhor não pegar mais arquivos de quem { $n ->
        [one] mandou este arquivo e não abri-lo por conta própria.
       *[other] mandou estes arquivos e não abri-los por conta própria.
    }
    .ok = Entendi

windows-viewer-count = { $n } de { $all }
windows-viewer-next = Próxima
windows-toast-in = { $what } (em “{ $game }”)

windows-way-own = Como instalação separada
    .tip = Pasta própria: mods, configurações e mundos próprios. Seu jogo não muda.
windows-way-add = Adicionar aos meus mods
    .tip = Os mods do pacote ficam junto com os seus em "{ $game }". Seus mods continuam.
windows-way-advice = recomendado
windows-way-name = Nome
windows-way-folder = Pasta
windows-way-other-folder = Outra pasta…
windows-way-mine = Levar minhas configurações do jogo: controles, idioma, som e lista de servidores
windows-way-will = O que vai acontecer
windows-way-will-install = O launcher do Minecraft terá a instalação "{ $name }" com pasta de jogo própria.
windows-way-will-plain = O launcher baixa o jogo na primeira vez que abrir.
windows-way-will-loader = O Modivi coloca lá o { $loader } { $version } para o Minecraft { $mc }. O launcher baixa o jogo na primeira vez que abrir.
windows-way-will-files = { $n ->
    [one] { $n } arquivo do pacote vai
   *[other] { $n } arquivos do pacote vão
} para a pasta.
windows-way-will-remove = Você pode remover essa instalação inteira em "{ games-title }": nada é apagado, a pasta vai para os backups.
windows-way-line = •  { $line }
windows-way-what = O que levar: { $n } de { $total }
windows-way-launcher = Feche o launcher do Minecraft se estiver aberto: ele regrava a lista de instalações.
windows-way-ok = Criar instalação
windows-toast-show = Mostrar
windows-way-where = Onde jogar
windows-way-official = { games-official }
windows-way-will-modrinth = O Modrinth App ainda não instalou este jogo para você, então ele mesmo abre o pacote: instala o jogo e cria uma instalação na hora.
windows-way-will-theirs = O { $launcher } baixa os mods e o próprio jogo. A nova instalação aparece em "{ games-title }" quando você voltar ao Modivi; ela é removida no próprio { $launcher }.
windows-way-open = Abrir no { $launcher }
windows-way-opened = O { $launcher } está abrindo com o pacote
windows-way-not-opened = Não deu para abrir o { $launcher }
windows-way-will-install-in = O { $launcher } terá a instalação "{ $name }".
windows-way-will-their-loader = O { $launcher } baixa o { $loader } { $version } para o Minecraft { $mc } e o próprio jogo na primeira vez que abrir.
windows-way-will-their-plain = O { $launcher } baixa o próprio jogo na primeira vez que abrir.
windows-way-will-remove-in = Você pode remover essa instalação no próprio { $launcher }.
windows-way-close = Feche o { $launcher } se estiver aberto: o Modivi grava a nova instalação na lista dele.
windows-way-will-their-ready = O { $launcher } já tem o Minecraft { $mc } com { $loader } { $version }: a instalação fica pronta para jogar na hora.

windows-way-archive = O inicializador abrirá o arquivo inteiro, inclusive mods de fora do Modrinth. O Modivi não os verificará com o antivírus. Abra apenas pacotes confiáveis.

## Updates less than a day old
# Under a mod in the question before updating, while its new version is less than a day old. $ago: "2 hours ago" (ui-ago-…).
windows-fresh = [Saiu { $ago }](term-fresh)
# The same, ticked all the same: another ticked mod cannot go without it. $name: that mod.
windows-fresh-needed = [Saiu { $ago }](term-fresh), mas “{ $name }” precisa dela
# Over the list: so new, they came unticked. $n: how many; $all: "yes" when it is every one of the list.
windows-fresh-note = { $all ->
        [yes] Todas estas atualizações saíram há menos de um dia, por isso nenhuma está marcada. Você pode esperar até amanhã ou marcar o que precisar.
       *[no] { $n } { $n ->
            [1] atualização saiu há menos de um dia, por isso não está marcada. Se precisar dela agora, marque.
           *[other] atualizações saíram há menos de um dia, por isso não estão marcadas. Se precisar delas agora, marque.
        }
    }
