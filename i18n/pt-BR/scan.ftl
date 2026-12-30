scan-profile-plain = { $mc } — sem mods
scan-profile = { $mc } — { $loader } { $version }
scan-loader-none = jogo sem mods

scan-file-not-pack = não é um pacote
scan-file-broken = o arquivo está danificado
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Não foi possível ler { $file }. Verifique de novo em instantes.
scan-unread-short = Ainda não foi possível ler o arquivo
scan-file-not-resourcepack = não é um pacote de recursos (talvez seja um arquivo compactado com pacotes dentro)
scan-file-not-shader = não é um shader
scan-file-not-datapack = não é um pacote de dados
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = é um plugin para servidores Paper e Spigot, não um mod

scan-folder-mods = mods
scan-folder-packs = pacotes de recursos
scan-folder-shaders = shaders
scan-folder-datapacks = pacotes de dados
scan-folder-plugins = plugins
scan-folder-world = pacotes de dados do mundo “{ $world }”

scan-fix-remove = Tirar
scan-fix-remove-old = Tirar a antiga
scan-fix-remove-name = Tirar “{ $name }”
scan-fix-update = Atualizar “{ $name }”
scan-fix-loader = Atualizar { $loader } para { $version }
scan-fix-download = Baixar “{ $name }”
scan-fix-replace = Trocar por { $version }
scan-library-off = Seus mods precisam de “{ $name }”. Ele está desativado.
scan-library-choice = Não foi possível escolher um mod para “{ $mod }”. Confira os mods desativados na lista.
scan-enable-changed = Não foi possível ativar o mod. Verifique o jogo e os arquivos novamente.
scan-fix-enable = Ativar “{ $name }”
scan-fix-off = Desativar “{ $name }”
scan-fix-keep-on = Deixar ativado
scan-fix-config-back = Voltar como estava
scan-fix-config-reset = Redefinir configurações

scan-loader-new = Saiu uma versão nova de { $loader }: { $version } (você tem { $have }). Não é obrigatório atualizar, mas alguns mods novos precisam dela.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Saiu uma versão nova de { $loader }: { $version } (você tem { $have }). Parece que esta versão do jogo foi configurada à mão. O Modivi não mexe nela, para não se perder o que foi adicionado: o instalador do site coloca uma nova ao lado, sem essas adições. Não é obrigatório atualizar, mas alguns mods novos precisam dela.
scan-loader-new-other = Saiu uma versão nova de { $loader }: { $version } (você tem { $have }). Ela é instalada por { $launcher }: dá para atualizar nas configurações da instância. Não é obrigatório atualizar, mas alguns mods novos precisam dela.
scan-loader-new-server = Saiu uma versão nova de { $loader }: { $version } (o servidor tem { $have }). Dá para atualizar com o mesmo instalador com que o servidor foi montado. Não é obrigatório atualizar, mas alguns mods novos precisam dela.
scan-stray = Na pasta “{ $folder }” há “{ $file }”, mas o jogo não enxerga arquivos assim. Provavelmente está sobrando.
scan-nested = Na pasta “{ $folder }”, dentro de “{ $mods }”, { $n ->
        [one] há { $n } mod
       *[other] há { $n } mods
    } — o jogo não carrega mods de pastas dentro de “{ $mods }”.
scan-config-broken = As configurações de “{ $name }” estão quebradas (arquivo “{ $file }”, linha { $line }). Por isso o jogo pode não abrir.
scan-config-broken-file = O arquivo de configuração “{ $file }” está quebrado (linha { $line }). Por isso o jogo pode não abrir.
scan-twice = “{ $name }” está instalado duas vezes. O jogo vai usar só uma cópia — é melhor tirar a antiga.
scan-not-a-mod = “{ $file }” não parece um mod — o jogo não vai carregá-lo.
scan-not-a-mod-why = “{ $file }” não parece um mod — o jogo não vai carregá-lo ({ $why }).
scan-wrong-loader = “{ $name }” foi feito para { $wants }. Não vai funcionar com { $have } na versão escolhida.
# Multiple loaders and no reliable last launch.
scan-choose-game = Escolha a versão do jogo no topo da janela para verificar os mods. O Modivi não conseguiu identificar a última versão usada.
scan-server-only = “{ $name }” serve só para servidores — no jogo normal ele não faz nada.
scan-client-only = “{ $name }” é um mod do lado do cliente: num servidor ele sobra e pode impedir o servidor de ligar.
scan-client-skipped = “{ $name }” é um mod do lado do cliente: o servidor não o carrega. Ele não atrapalha, mas aqui sobra; você pode remover.
scan-dep-missing = “{ $name }” precisa de mais um mod, “{ $mod }”{ $count ->
        [0] {""}
       *[other] {" "}(versões { $rule })
    }, e você não o tem.{ $search ->
        [failed] {" "}Não foi possível achá-lo no Modrinth — procure pelo nome.
        [unfit] {" "}Não há versão para o seu jogo no Modrinth.
       *[other] {""}
    }
scan-wrong-game = “{ $name }” foi feito para outra versão do jogo (precisa da versão { $rule }, e você tem a { $have }).
scan-dep-version = “{ $name }” precisa de outra versão de “{ $dep }”: precisa da versão { $rule }, e a instalada é a { $have }.{ $installer ->
        [yes] {" "}Atualize { $dep } pelo instalador dele.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = “{ $name }” só funciona com outra versão de “{ $mod }”: ele precisa de { $rule }, e para os outros mods serve a { $other }. Junto com eles, não vai abrir.
scan-dep-optional = “{ $name }” não funciona com qualquer versão de “{ $dep }”: serve a { $rule }, e a instalada é a { $have }. Com os dois juntos, o jogo não vai abrir.
scan-rule-or = {" "}ou{" "}
scan-breaks = “{ $name }” e “{ $other }” não funcionam juntos — quem diz isso é o autor. Fique só com um.
scan-conflicts = “{ $name }” e “{ $other }” podem funcionar mal juntos — quem diz isso é o autor.
scan-incompatible = “{ $name }” e “{ $other }” não funcionam juntos (assim está indicado no Modrinth). Fique só com um.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] “{ $name }” { $version } usa partes de “{ $other }” que a versão { $new } não tem.
   *[0] “{ $name }” { $version } usa partes de “{ $other }” que a versão { $new } não tem e pode não funcionar direito.
}
scan-unused-library = “{ $name }” é uma biblioteca de outros mods, mas agora nenhum deles precisa dela. Dá para tirá-la.
scan-bad-file = Na pasta “{ $folder }” há “{ $file }”: { $problem }.
scan-datapack-format = O pacote de dados “{ $name }” do mundo “{ $world }” foi feito para outra versão do jogo — pode não funcionar (formato { $lo }–{ $hi }, o jogo pede { $want }).
scan-pack-format = { $state ->
        [on] Para o jogo, o pacote de recursos “{ $name }” é de outra versão, então ele vai desativar o pacote ao iniciar. Você pode deixá-lo ativado, mas parte das imagens pode ficar errada
       *[off] O pacote de recursos “{ $name }” foi feito para outra versão do jogo — parte das imagens pode ficar errada
    }{ $told ->
        [no] {""}
       *[yes] {" "}(formato { $lo }–{ $hi }, o jogo pede { $want })
    }.
scan-pack-missing = O pacote de recursos “{ $name }” está ativado no jogo, mas o arquivo dele não existe. Ao iniciar, o próprio jogo vai tirá-lo da lista.
scan-project-gone = O mod “{ $name }” sumiu inteiro do Modrinth, embora antes estivesse lá. Isso acontece quando encontram um vírus no mod — ou quando o autor simplesmente o apaga. É melhor tirá-lo até você saber o que aconteceu.
scan-version-gone = A sua versão do mod “{ $name }” foi tirada do Modrinth. Normalmente tiram assim as versões antigas, mas às vezes as que têm vírus. É melhor instalar outra.
scan-unknown-origin = Não sei de onde vem o mod “{ $name }”: no Modrinth não há um arquivo assim. Foi você que baixou, do CurseForge, do GitHub ou do site do autor? Então está tudo certo. Se não lembra de onde veio, é melhor tirar.
scan-world-lacking = Você jogou { $place } com o mod “{ $name }”, mas { $state ->
        [off] agora ele está desativado
       *[missing] agora ele não está aqui
    }. Se entrar lá sem ele, tudo o que veio dele vai sumir para sempre.
scan-overlap = “{ $pack }” troca { $n } { $n ->
        [1] imagem
       *[other] imagens
    } de “{ $other }”. Isso é normal — é assim que os pacotes funcionam.

scan-keep-fits = esta versão serve também para a nova
scan-keep-likely = provavelmente vai abrir assim mesmo
scan-keep-unknown = não está no Modrinth — veja no site do autor
