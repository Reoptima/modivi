# Texts of src/world/advancements: the tab of a world’s window about advancements.

advancements-look = { $look ->
        [cat-all_black] Preto
        [cat-black] Preto e branco
        [cat-british_shorthair] Britânico de pelo curto
        [cat-calico] Tricolor
        [cat-jellie] Jellie
        [cat-persian] Persa
        [cat-ragdoll] Ragdoll
        [cat-red] Laranja
        [cat-siamese] Siamês
        [cat-tabby] Rajado
        [cat-white] Branco
        [wolf-ashen] Cinzento
        [wolf-black] Preto
        [wolf-chestnut] Castanho
        [wolf-pale] Pálido
        [wolf-rusty] Ferrugem
        [wolf-snowy] Nevado
        [wolf-spotted] Malhado
        [wolf-striped] Listrado
        [wolf-woods] Da floresta
        [frog-cold] Frio
        [frog-temperate] Temperado
        [frog-warm] Quente
       *[other] { $name }
    }

## The tab

advancements-reading = Lendo os progressos do jogo e dos mods…
advancements-lost = O arquivo do jogo não foi encontrado, e é nele que ficam os nomes e as condições dos progressos. Abra o jogo uma vez e abra o mundo de novo.
advancements-old = Nesta versão do jogo ainda não há progressos assim: eles apareceram na versão 1.12.
advancements-empty = Neste jogo não há nenhum progresso com nome.
advancements-page-left = O que falta
advancements-page-days = Histórico
# Opens a picture of the world to keep or to show (recap.ftl).
advancements-recap = Resumo do mundo…
    .tip = Uma imagem para guardar ou mostrar aos amigos: uma vista deste mundo, números e progressos.

## The players' menu

# For a screen reader. $name: the player whose advancements are shown.
advancements-player = Progressos de: { $name }
advancements-you = é você
# $seen: when they last played ("28 ноября", "это ты"); $played: how long in all ("142 ч").
advancements-seen = { $seen } · { $played }
advancements-others = Outros jogadores

## The tiles and the lists

advancements-all = Tudo junto
advancements-of = { $n } de { $all }
# Mods whose tiles found no room; a data pack's are there too.
advancements-more = mais { $n } { $n ->
        [1] mod
       *[other] mods
    }
advancements-rest = mais { $n }
advancements-nearly = Quase pronto
advancements-nearly-none = Nada foi começado ainda. Escolha acima o jogo ou um mod para ver tudo o que dá para alcançar.
advancements-hidden = Progressos ocultos: { $n }. O jogo vai mostrá-los quando forem alcançados.
advancements-unknown = { $n ->
        [1] Mais { $n } progresso foi alcançado, mas o nome dele não está aqui: deve ser de um mod que não está
       *[other] Mais { $n } progressos foram alcançados, mas os nomes deles não estão aqui: devem ser de mods que não estão
    } no jogo agora.

## One advancement

advancements-done = alcançado
advancements-done-on = alcançado em { $date }
advancements-date = { $date } de { $year }
advancements-not-yet = ainda não
advancements-left = { $n ->
        [1] falta { $n }
       *[other] faltam { $n }
    }
advancements-found = { $n } de { $all } prontos
# For a screen reader. $found: "Готово 49 из 56", $names: what is not done yet.
advancements-found-but = { $found }. Falta: { $names }
advancements-lacking = O que falta
advancements-any = Qualquer um serve
advancements-or = { $a } ou { $b }
# $a: the first of them, $n: how many more would do.
advancements-or-more = { $a } ou qualquer um dos outros { $n }
advancements-show = Mostrar
# What is to be done with a thing or a mob still lacking.
advancements-deed = { $deed ->
        [eat] falta comer
        [beat] falta derrotar
        [breed] falta procriar
        [tame] falta domesticar
        [get] falta conseguir
        [make] falta fazer
        [put] falta colocar
       *[visit] falta visitar
    }

## Where a biome is

advancements-land-way = { $n } { $n ->
        [one] bloco
       *[other] blocos
    } para o { $dir ->
        [n] norte
        [ne] nordeste
        [e] leste
        [se] sudeste
        [s] sul
        [sw] sudoeste
        [w] oeste
       *[nw] noroeste
    }
advancements-land-here = bem perto
advancements-land-seen = existe na terra explorada
# In another dimension. $dim: "Незер", $way: one of the texts above.
advancements-land-in = { $dim }: { $way }
advancements-land-none = não existe na terra explorada
advancements-land-under = debaixo da terra, não aparece no mapa
advancements-land-looking = procurando no mapa…
advancements-fair = O jogo limpo está ativado: a busca é só onde os jogadores já estiveram.

## The days

advancements-days-none = Aqui vão aparecer os dias em que progressos foram alcançados.
advancements-day = { $n } { $n ->
        [1] progresso
       *[other] progressos
    }
# Under the day's number ("28 ноября" in two lines).
advancements-month = { $month ->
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
    }
advancements-month-year = { $month } { $year }
advancements-weekday = { $day ->
        [1] segunda-feira
        [2] terça-feira
        [3] quarta-feira
        [4] quinta-feira
        [5] sexta-feira
        [6] sábado
       *[7] domingo
    }
