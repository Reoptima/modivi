# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } e { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Verifiquei hoje às { $time }.
        [1] Verifiquei ontem às { $time }.
       *[other] Verifiquei em { $when }.
    }
wait-count = { $n ->
        [one] { $n } mod de { $all } está pronto.
       *[other] { $n } mods de { $all } estão prontos.
    }

wait-page = Esperar os mods
    .about = Marque os mods sem os quais você não vai passar, e em “{ main-nav-home }” vai dar para ver quais já saíram para a { $version }.
    .go = Esperar a { $version }…
wait-page-next = Esperar a próxima versão
    .about = Quando sair uma versão nova do Minecraft, em “{ main-nav-home }” vai dar para ver quais mods estão prontos para ela.
    .go = Esperar a próxima
wait-page-waiting = Esperando { $n } { $n ->
        [one] mod
       *[other] mods
    }
wait-page-names = { $names }.
wait-who = Escolher mods…
wait-stop = Parar de esperar

wait-choose = Esperar o Minecraft { $version }
    .about = Marque os mods sem os quais você não vai passar. Quando todos os marcados saírem para a { $version }, vai aparecer em “{ main-nav-home }” o botão para passar.
    .ok = Esperar
wait-choose-ready = { $n ->
        [one] { $n } mod de { $all } já está pronto
       *[other] { $n } mods de { $all } já estão prontos
    }
wait-choose-list = Ainda não estão prontos
wait-choose-risk = Sem ele vão sumir coisas em { $place }
wait-choose-held = Já saiu, mas precisa { $kind ->
        [library] da biblioteca
       *[mod] do mod
    } { $needs }, que ainda não saiu
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Já saiu, mas ainda não funciona junto com { $needs }
wait-choose-stale = Sem atualização há mais de um ano, pode nunca sair
wait-choose-updated = Atualizado { $ago }
wait-choose-not-yet = Ainda não tem versão para ela
wait-choose-libraries = Não precisa marcar as bibliotecas: um mod conta como pronto quando as que ele precisa também saíram.
wait-choose-unknown = { $n ->
        [1] { $names } não é do Modrinth, então não consigo saber dele. Veja na página do autor.
       *[other] { $names } não são do Modrinth, então não consigo saber deles. Veja nas páginas dos autores.
    }
wait-choose-net = Enquanto você espera, o Modivi pergunta uma vez por dia ao Modrinth e ao { $loader } o que saiu.

wait-home = Esperando o Minecraft { $version }
wait-home-next = Esperando a próxima versão do Minecraft
    .text = A mais nova agora é a { $version }, e você já tem. Quando sair a próxima, eu mostro quais mods estão prontos para ela.
wait-home-ready = Todos os mods que você esperava já saíram para o Minecraft { $version }
wait-home-off = { $n ->
        [1] { $names } ainda não saiu: vai ser desligado na troca.
       *[other] { $names } ainda não saíram: vão ser desligados na troca.
    }
wait-home-asking = Vendo o que já saiu…
wait-home-silent = Ainda não consegui saber o que saiu. Vou tentar de novo mais tarde.
wait-home-loader = O { $loader } ainda não saiu para ela, e sem ele os mods não funcionam.
wait-home-newer = A { $version } já saiu, e os mods podem sair direto para ela.
wait-home-held = Só falta { $name }: ele já saiu, mas { $kind ->
        [library] a biblioteca dele,
       *[mod] o mod de que ele precisa,
    } { $needs }, ainda não.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Só falta { $name }: ele já saiu, mas ainda não funciona junto com { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = As versões novas já saíram, só falta verificar os arquivos.
wait-home-part = { $n ->
        [1] { $came } já saiu.
       *[other] { $came } já saíram.
    } Ainda faltam: { $rest }.
wait-home-names = Ainda faltam: { $names }.
wait-home-old = { $site ->
        [none] Era assim { $ago }: desde então não há conexão.
       *[other] Era assim { $ago }: desde então o { $site } não responde.
    }
wait-newer = Esperar a { $version }
wait-how = Como passar
wait-absent = Esperando mais { $n } { $n ->
        [one] mod
       *[other] mods
    } para a { $version }
    .about = { $names }. Quando saírem, você instala daqui.
wait-put = Já saíram para a { $version }: { $names }
    .ok = Instalar
wait-missing = Estes mods não existiam para a { $version } quando o jogo foi instalado. Quando saírem, o botão “{ wait-put.ok }” aparece em “{ main-nav-home }”.
wait-missing-out = { $name }: já saiu
