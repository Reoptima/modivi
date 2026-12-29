crash-what-block = bloco
crash-what-mob = criatura
crash-what-item = item
crash-what-picture = imagem

crash-when = { $day } de { $month ->
        [1] janeiro
        [2] fevereiro
        [3] março
        [4] abril
        [5] maio
        [6] junho
        [7] julho
        [8] agosto
        [9] setembro
        [10] outubro
        [11] novembro
       *[12] dezembro
    }, { $time }
crash-span-day = { $from }–{ $to }
crash-span-days = { $from } — { $to }

crash-pc-memory = O computador ficou sem [memória RAM](term-ram) e o [Java](term-java) precisou parar. Antes de jogar, feche o navegador e outros programas pesados.
crash-pc-memory-too-much = O computador ficou sem [memória RAM](term-ram) e o [Java](term-java) precisou parar. Antes de jogar, feche o navegador e outros programas pesados. Além disso, o jogo recebeu memória demais: { $now } GB dos { $pc } GB do computador. É melhor deixar { $give } GB para ele.
crash-memory-give = O jogo ficou sem [memória](term-game-memory): ele podia usar até { $now } GB. Dê { $give } GB a ele — o computador tem { $pc } GB e vai sobrar o bastante para os outros programas.
crash-memory-max = O jogo ficou sem [memória](term-game-memory) e não dá para dar a ele mais de { $now } GB: o computador tem só { $pc } GB. Ajuda diminuir a distância de renderização nas opções do jogo ou usar menos mods.
crash-memory-launcher = O jogo ficou sem [memória](term-game-memory). Dê mais a ele: no launcher do Minecraft, abra “Instalações”, escolha a sua versão, clique em “Mais opções” e, em “[Argumentos da JVM](term-jvm-args)”, aumente o número depois de -Xmx (-Xmx6G são 6 GB).
crash-memory-launcher-had = O jogo ficou sem [memória](term-game-memory) (tinha até { $mb } MB). Dê mais a ele: no launcher do Minecraft, abra “Instalações”, escolha a sua versão, clique em “Mais opções” e, em “[Argumentos da JVM](term-jvm-args)”, aumente o número depois de -Xmx (-Xmx6G são 6 GB).
crash-memory-other = O jogo ficou sem [memória](term-game-memory). Dê mais a ele: abra as configurações desta instância em { $launcher } e aumente lá a memória.
crash-memory-other-had = O jogo ficou sem [memória](term-game-memory) (tinha até { $mb } MB). Dê mais a ele: abra as configurações desta instância em { $launcher } e aumente lá a memória.
crash-java-mod = “{ $name }” foi feito para uma versão mais nova do Minecraft: ele precisa do [Java](term-java) { $need }, e o jogo usa o Java { $have }. Instale a versão desse mod que seja para o seu jogo.
crash-java-some = Algum mod foi feito para uma versão mais nova do Minecraft: ele precisa do [Java](term-java) { $need }, e o jogo usa o Java { $have }. Instale mods feitos para a sua versão do jogo.
crash-java-newer = Algum mod foi feito para uma versão do Minecraft mais nova que a sua. Instale mods feitos para a sua versão do jogo.

crash-missing-in-game = { $who ->
        [named] “{ $name }”
       *[some] Algum mod
    } procura no próprio jogo algo que não existe: ele foi feito para outra versão do Minecraft. Instale a versão desse mod que seja para o seu jogo.
crash-missing-in-mod = { $who ->
        [named] “{ $name }”
       *[some] Algum mod
    } procura em “{ $owner }” algo que não está lá: as versões deles não combinam. Atualize os dois — ou volte para a versão anterior de “{ $owner }”, se você o atualizou há pouco.
crash-missing-mod = { $who ->
        [named] “{ $name }”
       *[some] Algum mod
    } procura uma parte de outro mod ({ $part }) e ela não existe. Provavelmente falta mais um mod: na página do mod está escrito do que ele precisa.
crash-mixin = “{ $name }” não conseguiu encaixar o próprio código no jogo. Isso acontece quando o mod foi feito para outra versão do Minecraft ou atrapalha outro mod. Atualize-o — ou desative-o.
crash-loading = O mod “{ $name }” não carregou, e o jogo parou. Isso acontece quando ele foi feito para outra versão do Minecraft ou tem um erro. Atualize-o — ou desative-o.
crash-disk-full = O disco ficou sem espaço e o jogo não conseguiu gravar um arquivo. Libere espaço: em “{ space-title }” dá para ver o que ocupa mais.
crash-gpu = O jogo rodou na placa de vídeo mais fraca, “{ $used }”, embora o computador tenha uma mais forte: “{ $better }”. { $os ->
    [windows] Ative-a para o Minecraft: nas configurações de gráficos do Windows, clique em “{ $browse }”, { $java ->
            [found] escolha o Java do jogo (dá para copiar o caminho com o botão)
           *[unknown] escolha o javaw.exe com que o jogo é aberto
        } e marque “{ $high }”.
    [macos] Para o jogo usar a mais forte, desative a troca automática de gráficos nas configurações de bateria do macOS.
   *[other] Abra o jogo na mais forte: muitos launchers têm uma configuração para isso e, sem ela, ajuda a variável de ambiente DRI_PRIME=1 (com placa NVIDIA, o comando prime-run).
}
crash-browse = Procurar
crash-high-performance = Alto desempenho
crash-driver = Foi o driver da placa de vídeo que falhou, não o jogo. O que mais costuma ajudar é instalar um driver novo, do site do fabricante da placa de vídeo.
crash-driver-vendor = Foi o driver da placa de vídeo que falhou, não o jogo. O que mais costuma ajudar é instalar um driver novo, do site de { $vendor }.
crash-maximum = { $rule } ou anterior
crash-fabric-missing = Naquele momento, faltava { $target } para { $owner }.
crash-fabric-conflict = { $owner } é incompatível com { $target }. A versão instalada era { $found }.
crash-fabric-version = { $owner } precisava de { $target }. A versão instalada era { $found }.
crash-fabric-unknown = { $name } — nenhuma versão ativa confirmada
crash-fabric-now = Agora no jogo · { $list }
crash-startup = O carregador de mods se recusou a iniciar o jogo: faltam alguns mods ou eles não combinam entre si. Olhe a página “Meu jogo” — provavelmente já tem um botão que resolve isso.
crash-shaders-not-it = Os shaders não têm culpa: o jogo dava crash tanto com eles quanto sem eles.
crash-shaders-on = Na hora do crash, os shaders { $names } estavam ativados.
crash-shaders-try = Na hora do crash, os shaders { $names } estavam ativados. Teste outro shader ou jogue sem shaders: se o crash sumir, a culpa é deles.
crash-suspect-gone = “{ $name }” já foi tirado desde então. Se o crash não se repetir, a culpa era dele.
crash-suspect-updated = “{ $name }” foi atualizado desde então (era { $then }, agora é { $now }) — talvez já tenham corrigido o erro.
crash-suspect-off = Desative “{ $name }” e repita os mesmos passos no jogo. Depois reative o mod e compare o resultado.
crash-suspect-several = Pelo relatório não dá para ver qual destes mods tem a culpa. Teste um de cada vez, começando por “{ $name }”: desative-o, repita os mesmos passos no jogo e ative-o de novo. Se sem algum dos mods o crash não acontecer, o mais provável é que a culpa seja dele.
crash-no-suspect = Pelo relatório não dá para ver qual mod tem a culpa. Se o crash se repetir, abra o relatório e mostre para quem montou os mods ou para o autor do mod.
crash-only-engine = No erro aparecem só mods por onde passa quase tudo — eles quase nunca têm culpa. Se o crash se repetir, mostre o relatório para o autor de um deles.
crash-pack = Também dá para desativar por um tempo o pacote de recursos “{ $name }”: ele muda justamente aquilo em que o jogo quebrou.
