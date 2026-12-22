# Texts of src/care.rs: a .jar dropped onto the window, pinned versions, mods that do not work together, abandoned mods.

## A pinned version
care-pin = Fixar esta versão
care-pin-tip = Assim “Atualizar tudo” não mexe neste arquivo, e ele não fica com a marca de atualização. Você sempre pode atualizar por conta própria.
care-pin-on = Fixado: “Atualizar tudo” não mexe nele.
care-pin-held = Saiu a versão { $version }, mas o arquivo está fixado, então não vai se atualizar sozinho.
care-pin-update = Atualizar mesmo assim
care-pin-update-tip = Continua fixado, já na versão nova.
care-pin-mark = Fixado: “Atualizar tudo” não mexe nele
care-pin-mark-held = Fixado. Versão nova: { $version }

## Mods that do not work together, from the list inside Modivi
care-known-renderer = “{ $a }” e “{ $b }” não funcionam juntos: os dois mudam como o jogo desenha o mundo. O jogo pode não abrir ou dar crash.
care-known-shaders = “{ $a }” e “{ $b }” não funcionam juntos: os dois trazem shaders e atrapalham um ao outro. O jogo pode não abrir ou dar crash.
care-known-replaced = “{ $b }” já faz tudo o que “{ $a }” fazia, e juntos eles atrapalham um ao outro.
care-known-fix = Desativar “{ $name }”

## Abandoned mods
care-stale = “{ $name }” está há muito tempo sem atualização: a última mudança foi há mais de { $years ->
        [1] um ano
       *[other] { $years } anos
    }, e no Modrinth não há versão dele para { $mc }. Enquanto funcionar, tudo bem.
care-archived = Os autores não desenvolvem mais “{ $name }”: no Modrinth ele está arquivado. Enquanto funcionar, tudo bem.
care-stale-home = { care-stale } Na página dele há mods parecidos.
care-archived-home = { care-archived } Na página dele há mods parecidos.
care-similar = Mods parecidos
care-similar-wait = Procurando mods parecidos…
care-similar-none = Não apareceu nenhum mod parecido para o seu jogo.
care-similar-error = Não deu para procurar mods parecidos: { $error }
care-similar-tip = Abrir a página deste mod
care-similar-line = { $author } · { $count } { $n ->
        [one] download
       *[other] downloads
    } · { $about }
