share-pack-file = Modpack { $mc } { $time }
share-pack-name = Modpack { $mc }
share-pack-summary = Feito no Modivi

share-server-folder = Mods para o servidor { $mc } { $time }
share-server-readme = LEIA-ME
share-server-title = Mods para um servidor de Minecraft { $mc }
share-server-put = Coloque todos os .jar desta pasta na pasta mods do servidor.
share-server-loader = O servidor precisa do { $loader } { $version } para o Minecraft { $mc }.
share-server-no-loader = O servidor precisa do Minecraft { $mc }.
share-server-taken = Incluídos: { $n }.
share-server-left = Não incluídos — só são necessários no próprio jogo, o servidor não precisa deles ({ $n }):
share-server-unsure = Incluídos por precaução — não há dados sobre eles no Modrinth ({ $n }):

share-list-title = Meus mods para o Minecraft { $game }
share-list-mods = Mods ({ $n }):
share-list-packs = Pacotes de recursos ({ $n }):
share-list-shaders = Shaders ({ $n }):

share-no-index = o arquivo não tem lista de mods — não é um modpack do Modrinth (.mrpack)
share-no-name = sem nome
share-other-game = O modpack foi feito para o Minecraft { $theirs }, e você escolheu a versão { $mine }.
share-other-loader = Os mods do modpack são para { $theirs }, e você tem { $mine }.
share-offline = Sem conexão com o Modrinth: agora não há com o que comparar os arquivos, e não consegui saber as versões dos mods do modpack. Onde não estiver claro qual é mais nova, decida você.
share-lan-offline = Sem conexão com o Modrinth. Agora não posso conferir os arquivos do outro computador. Confira a seleção.
share-strange = Um mod é um programa. Os mods sem marca não são do Modrinth: o Modrinth não conhece esses arquivos, e não há com o que compará-los. Marque-os se você confia em quem os enviou.
share-strange-offline = Um mod é um programa. Agora não há com o que comparar os mods sem marca: sem conexão com o Modrinth. Marque-os se você confia em quem os enviou.
share-have = Você já tem, exatamente iguais: { $n }.
share-foreign = Vou pular os arquivos que não são do Modrinth: { $n }.
share-other-files = Nas configurações e nos outros arquivos do modpack ({ $n }) eu não mexo — só nos mods, pacotes de recursos e shaders.
share-kept-newer = { $name }: você tem { $ours }, que é mais nova que a do modpack ({ $theirs })
share-update-line = { $name }: de { $ours } para { $theirs }
share-unsure-line = { $name }: você tem { $ours }, no modpack é { $theirs }
share-ver-unsure = você tem { $ours }, o modpack tem { $theirs }
share-group-get = Você não tem — baixar
share-group-take = Você não tem — pegar do arquivo do modpack
share-group-newer = Mais novo no modpack — atualizar
share-group-unsure = Não sei qual é mais novo — trocar pela versão do modpack?
share-group-friend = Você não tem — pegar por Wi-Fi
share-group-friend-unknown = Você não tem — pegar por Wi-Fi (o Modrinth não conhece esses arquivos)
share-group-strange = Mods que não são do Modrinth — instalar se você confia em quem enviou
share-picture-none = nesta imagem não tem nenhum modpack do Modivi
share-picture-newer = esta imagem foi feita por uma versão mais nova do Modivi — atualize o programa
share-picture-gone = Vou pular os arquivos que não estão mais no Modrinth: { $n }.

share-group-world = O mundo — para “Um jogador”

share-world-line = “{ $world }” ({ $size })

share-world-line-renamed = “{ $world }” ({ $size }). Você já tem um mundo com esse nome, então este vai se chamar “{ $name }”.

share-world-programs = Vou pular { $n ->
    [one] { $n } programa
   *[other] { $n } programas
} do mundo “{ $world }”: o mundo não precisa disso.

share-group-settings = Configurações do modpack
share-settings-line = Configurações de mods e do jogo do modpack: { $n } { $n ->
    [one] arquivo
   *[other] arquivos
}
share-settings-put = As configurações do modpack estão no lugar: { $n } { $n ->
    [one] arquivo
   *[other] arquivos
}
