# Texts of src/own_server/: «Servidor próprio», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client, its mods the modpack do cliente; a mod is
# do lado do cliente, do lado do servidor or needed on both (Modrinth's «Lado do cliente», «Lado do servidor»,
# «Cliente e servidor»).
# [words](term-…) marks words a tip explains: keep the mark round the same words of your language, with the
# same id. A line of a text may not start with "[".

# The page's name: «Ещё», Ctrl+K and the share button take it from here.
own_server-title = Servidor próprio
own_server-about = Um servidor numa pasta deste computador: o Modivi compara os mods dele com o modpack do cliente e ajuda a sincronizá-los.
own_server-empty = Mostre ao Modivi a pasta do seu servidor
    .text = Procure [server.properties](term-properties), a pasta mods e o arquivo de inicialização. O Modivi salva a análise na pasta modivi. Não iniciará o servidor.
own_server-add-first = Escolher a pasta do servidor
own_server-add = Adicionar servidor
    .tip = Escolher mais uma pasta de servidor
own_server-forget = Tirar da lista
    .tip = O servidor some só desta lista. A pasta e os arquivos dele ficam como estavam.
# The title of the system's window for picking a folder.
own_server-pick = Onde está o seu servidor?
own_server-reading = Lendo a pasta do servidor…
own_server-checking = Verificando os mods do servidor…
# $folder: the folder's path.
own_server-gone = Na pasta { $folder } não há mais servidor: ela foi movida ou apagada.

## What a picked folder is
own_server-is-game = Esta é a pasta de um jogo, não de um servidor
    .text = Em { $folder } estão os arquivos do cliente. Para um servidor, escolha a pasta onde está o [server.properties](term-properties).
own_server-as-game = Abrir como jogo
own_server-not-server = Aqui não há servidor
    .text = Em { $folder } não há nem [server.properties](term-properties) nem os arquivos que um servidor cria. Escolha a pasta de onde o servidor é iniciado.
own_server-both = Aqui há um jogo e um servidor
    .text = Em { $folder } estão os arquivos de um cliente e de um servidor. Abrir esta pasta como servidor?
    .ok = Abrir como servidor

## The server's card
own_server-on = Iniciado
own_server-off = Parado
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Minecraft { $mc } sem mods
own_server-runs-unknown = { $engine } · não deu para descobrir a versão do jogo
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = O servidor não tem [carregador de mods](term-loader): os mods ficam na pasta e não vão funcionar.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = O servidor responde em [{ $address }](term-address): { $online } de { $max } jogadores
    .note = Enquanto o servidor está iniciado, o Modivi não muda os arquivos dele. Olhar e comparar dá para fazer.
own_server-held = O servidor está iniciado: os arquivos dele estão em uso
own_server-silent = Em [{ $address }](term-address) ninguém responde: o servidor está parado
own_server-eula-none = O servidor nunca foi iniciado. Na primeira vez ele cria o arquivo eula.txt e para na hora: é assim que ele pede que você aceite a [EULA](term-eula).
own_server-eula-false = O servidor não vai iniciar enquanto o eula.txt não disser eula=true: é assim que se aceita a [EULA](term-eula). Leia o acordo e, se concordar, mude você mesmo: o Modivi não aceita por você.
own_server-eula-read = Ler a EULA
own_server-eula-open = Abrir o eula.txt
    .tip = O arquivo abre num programa de texto: troque false por true ali e salve
own_server-again = { common-check-again }
    .tip = Ler a pasta do servidor mais uma vez e perguntar se ele está iniciado
own_server-world = Abrir o mundo
    .tip = O mapa do mundo deste servidor, os jogadores e os progressos deles. Aqui o mundo é só para ver: o Modivi não muda nada nele.
own_server-folder = Abrir a pasta
own_server-history = { history-title }
    .tip = O que o Modivi mudou neste servidor. Toda mudança pode ser desfeita.
# $n: how many problems.
own_server-problems = O que atrapalha o servidor ({ $n })

## The server against the player's game, the client
own_server-verdict-in = O [modpack do cliente](term-client-pack) é igual ao servidor: os jogadores conseguem entrar com ele
# $n: how many mods.
own_server-verdict-maybe = Os mods são os mesmos, mas { $n } { $n ->
        [one] mod está
       *[other] mods estão
    } em outra versão: o servidor pode não deixar os jogadores entrarem
own_server-verdict-out = Com este [modpack do cliente](term-client-pack) não dá para entrar no servidor
own_server-verdict-game = O servidor tem outra versão do jogo ou outro [carregador de mods](term-loader)
own_server-count-not-on-server = No servidor { $n ->
        [one] falta { $n } mod
       *[other] faltam { $n } mods
    } do modpack do cliente
own_server-count-not-mine = No modpack do cliente { $n ->
        [one] falta { $n } mod
       *[other] faltam { $n } mods
    } do servidor
own_server-count-other = { $n } { $n ->
        [one] mod está
       *[other] mods estão
    } em outra versão
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = O modpack do cliente são os mods do seu jogo { $game }
own_server-asking-modrinth = Ainda estou perguntando ao Modrinth quais mods são [do lado do cliente](term-client-mod) e quais são [do lado do servidor](term-server-mod)…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = O servidor tem { $server }, e o cliente tem { $mine }. Primeiro é preciso ter a mesma versão do jogo e o mesmo [carregador de mods](term-loader): mods de outra versão não funcionam lá.
# $engine: the server's loader.
own_server-loader-where = O Modivi não muda o carregador do servidor. Ele é instalado com o instalador para servidor do site de { $engine }.
own_server-loader-none = O servidor não tem [carregador de mods](term-loader). Ele é instalado com um instalador para servidor, por exemplo o do site do Fabric. O Modivi não mexe nele.
own_server-to-server = Sincronizar com o cliente
    .tip = Colocar no servidor os mods do modpack do cliente de que ele precisa, trocar as outras versões pelas suas e tirar os mods do lado do cliente. Antes eu mostro uma lista com caixinhas.
    .ok = Sincronizar
    .note = Vou mudar a pasta do servidor “{ $name }”. Tudo o que for trocado ou tirado vai para uma cópia: dá para desfazer em “{ history-title }” deste servidor.
own_server-to-game = Trazer do servidor
    .tip = Colocar no cliente os mods do servidor que ele não tem e as versões mais novas deles. Antes eu mostro uma lista com caixinhas.
    .ok = Trazer
    .note = Vou pegar os mods da pasta do servidor “{ $name }” e colocar no seu jogo. Dá para desfazer em “{ history-title }”.
own_server-share = Compartilhar o modpack do cliente
    .tip = Passe aos jogadores o modpack do cliente como arquivo, imagem ou pelo Wi-Fi. Se ele for igual ao servidor, dá para entrar com ele.
own_server-nothing = Não há o que mudar: já está tudo igual
# A batch for a server that is running. $name: the server's folder.
own_server-running = O servidor “{ $name }” está iniciado
    .ok = { own_server-again }
    .note = Enquanto o servidor está iniciado, os mods não são mudados: ele os mantém em uso, e os novos só funcionariam depois de reiniciar. Pare o servidor e depois aperte “{ own_server-again }”.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = Cliente e servidor ({ $n })
    .text = Estes mods são necessários no [cliente](term-client) e no servidor, nas mesmas versões: senão o servidor não deixa o jogador entrar.
own_server-group-server = Mods do lado do servidor ({ $n })
    .text = Os [mods do lado do servidor](term-server-mod) só funcionam no servidor: no cliente eles não estão, e é assim mesmo.
own_server-group-game = Mods do lado do cliente ({ $n })
    .text = Os [mods do lado do cliente](term-client-mod) só funcionam no jogo: o servidor não precisa deles.
own_server-group-unknown = Lado não informado ({ $n })
    .text = O Modrinth não conhece estes mods, e os próprios mods não informam o seu [lado](term-side). Decida você.
own_server-group-notes = Só para você saber ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: no cliente { $mine }, no servidor { $theirs }
own_server-row-not-on-server = { $name } — não está no servidor
own_server-row-not-mine = { $name } — não está no cliente
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Iguais ({ $n }): { $names }
own_server-row-extra = { $name } — [mod do lado do cliente](term-client-mod) no servidor: pode impedi-lo de iniciar
own_server-row-skipped = { $name } — [mod do lado do cliente](term-client-mod) no servidor: o servidor não o carrega, você pode remover
own_server-row-unsure-mine = { $name } — está no cliente, no servidor não
own_server-row-unsure-theirs = { $name } — está no servidor, no cliente não

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Colocar no servidor
own_server-group-swap = O servidor tem outra versão — colocar a do cliente
own_server-group-extra = Mods do lado do cliente — tirar do servidor
own_server-group-out = Só estão no servidor, mas o cliente também precisa deles — tirar do servidor
own_server-group-unsure = Lado não informado — colocar no servidor
own_server-group-take = Colocar no cliente
own_server-group-newer = Mais novos no servidor
own_server-group-unsure-game = Lado não informado — colocar no cliente
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: de { $from } para { $to }{ $newer ->
        [theirs] {" "}(mais nova no servidor)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: de { $from } para { $to }
own_server-line-out = { $name }
# Under the window's list of what stays as it is.
own_server-kept = { $name } — mod do lado do servidor, fica

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Plugins ({ $n })
own_server-plugins-none = A pasta plugins ainda está vazia.
own_server-plugins-update-all = Atualizar todos ({ $n })
    .tip = Versões novas do Modrinth para este servidor. Primeiro mostro o que há de novo nelas.
# The tip of a plugin's switch.
own_server-plugin-is-on = O plugin está ativado. Um desativado fica na pasta, o servidor só não o carrega.
own_server-plugin-is-off = O plugin está desativado. Ative-o e o servidor o carregará na próxima inicialização.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = só para o Paper
own_server-plugin-not-on-modrinth = não está no Modrinth
own_server-plugin-settings = Configurações
# $version: the new version.
own_server-plugin-update = Atualizar para { $version }
own_server-settings = Configurações do servidor
    .tip = As propriedades do servidor (server.properties) e outros arquivos de configuração dele, na mesma janela das configurações dos mods
    .mods = As propriedades do servidor (server.properties) e as configurações dos mods dele, da pasta config, na mesma janela das configurações dos mods do jogo
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = não é um plugin
own_server-plugin-is-mod = é um mod, não um plugin: Paper e Spigot não executam mods
own_server-plugin-broken = não dá para ler o plugin.yml dele
# $file: the file; $why: one of the three above.
own_server-plugin-bad = Na pasta plugins há “{ $file }”: { $why }. Provavelmente ele está sobrando ali.
own_server-plugin-twice = O plugin “{ $name }” está duas vezes. O servidor carrega só um — melhor tirar o mais antigo.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = O plugin “{ $name }” precisa do plugin “{ $dep }”, e ele não está aqui. Sem ele, “{ $name }” não inicia.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = “{ $name }” foi feito para o Minecraft { $api } e mais novos, mas o servidor é { $mc }. O servidor não vai carregá-lo.
own_server-plugin-paper-only = “{ $name }” só funciona no Paper, e este servidor é Spigot.
