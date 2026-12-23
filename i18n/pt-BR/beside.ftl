beside-way-move = Passar
    .about = Este mesmo jogo vira { $to }. Mudou de ideia? Um botão traz de volta.
beside-way = Instalar ao lado
    .about = A { $from } fica como está, e a { $to } vira uma instalação separada, com a própria pasta.
beside-title = Instalar o Minecraft { $to } ao lado?
beside-worlds = Vou copiar mundos para o jogo novo
    .about = Na { $from } eles ficam como estão. Daí em diante são mundos diferentes: o que você constrói em um não aparece no outro.
beside-reading = Olhando os mundos e as configurações…
beside-lost = { $count ->
        [1] Na cópia do mundo { $worlds }
       *[other] Nas cópias dos mundos { $worlds }
    } vão sumir as coisas de { $mods }: { $n ->
        [1] esse mod ainda não saiu
       *[other] esses mods ainda não saíram
    } para a { $to }.
beside-takes = O QUE MAIS LEVAR DA { $from }
beside-take-own = Configurações do jogo e lista de servidores
beside-take-mods = Configurações dos mods
beside-take-packs = Pacotes de recursos e shaders: { $n }
beside-take-marks = Mapas, marcações e esquemas dos mods
beside-down = vou baixar
    .about = têm versão para a { $to }
beside-keep = vou copiar
    .about = devem funcionar
beside-gone = ficam de fora
    .about = ainda não saíram para a { $to }
beside-names = { $names }.
beside-gone-names = { $names }. Na { $from } { $n ->
        [1] ele continua.
       *[other] eles continuam.
    }
beside-wait = Esperar por eles: “{ main-nav-home }” vai mostrar quando saírem
beside-room = Tudo junto ocupa até { $need }; há { $free } livres no disco
beside-short = Tudo junto ocupa até { $need }; faltam { $lack } no disco. Desmarque o que não precisa ou libere espaço.
beside-close-game = Antes disso, feche o jogo.
beside-rest = mods e configurações
beside-carried = Tudo o que estava marcado foi copiado da { $version }
beside-made = O Minecraft { $to } está instalado ao lado da { $from }
beside-made-official = O launcher do Minecraft agora tem a instalação “{ $name }”. Ele baixa o jogo na primeira vez que você clicar em “Jogar”.
beside-made-theirs = O { $launcher } agora tem a instância “{ $name }”. Ele baixa o jogo na primeira vez que ela for aberta.
beside-made-mods = Ela tem { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    }{ $own ->
        [yes] {" "}e as suas configurações do jogo.
       *[no] .
    }
beside-made-worlds = { $n ->
        [1] O mundo { $names } foi copiado.
       *[other] Os mundos { $names } foram copiados.
    }
beside-made-old = A { $from } não mudou: os mesmos mods, configurações e mundos.
beside-made-failed = { $n ->
        [one] { $n } mod não foi baixado
       *[other] { $n } mods não foram baixados
    }. Dá para baixar o resto em “{ queue-title }”, com “{ ui-retry }”.
beside-made-gone = Ainda não saíram para a { $to }: { $names }. No jogo novo { $n ->
        [1] ele não está
       *[other] eles não estão
    }{ $wait ->
        [yes] ; “{ main-nav-home }” vai mostrar quando { $n ->
            [1] sair.
           *[other] saírem.
        }
       *[no] .
    }
beside-made-now = O Modivi está mostrando a { $from }. Dá para trocar quando quiser: clique no nome do jogo em “{ main-nav-home }”.
beside-made-open = Abrir a { $to } no Modivi
beside-made-stay = Ficar na { $from }
beside-remove-theirs = A instância sai do { $launcher }: os mods, as configurações e os mundos dela vão para os backups do Modivi. Nada é apagado; você pode trazê-la de volta em “{ history-title }”.
beside-played = Já jogaram lá nestes mundos
    .about = Eles vão embora com a pasta. Na { $from } ficam os mundos de antes, sem o que foi construído no jogo novo.
