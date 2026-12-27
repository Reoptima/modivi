# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = Configurações de “{ $name }”
settings-mod-about = As mesmas configurações do próprio mod. Tudo o que for salvo pode ser desfeito em “{ history-title }”.
settings-server-about = Arquivos de configuração do servidor. Tudo o que for salvo pode ser desfeito em “{ history-title }” deste servidor.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = Os arquivos de configuração do servidor e dos mods dele. Os quebrados ficam no topo: por causa deles o servidor pode não iniciar. Tudo o que for salvo pode ser desfeito em “{ history-title }” deste servidor.
settings-shader-title = Shader “{ $name }”
settings-shader-about = As mesmas configurações do Iris. Passam a valer quando o jogo abrir com este shader.
settings-all-title = Configurações dos mods
settings-all-about = Os arquivos de configuração de todos os mods, e os shaders. Os quebrados ficam em cima: por causa deles o jogo pode não abrir.
settings-search = Procurar uma configuração
settings-loading = Lendo as configurações…
settings-save = Salvar
    .tip = Primeiro mostra o que vai mudar. O arquivo antigo vai para o backup e pode ser trazido de volta.
settings-undo = Desfazer mudanças
    .tip = Voltar tudo como está agora no arquivo
settings-undo-ask = Desfazer as mudanças?
    .text = Tudo volta a ficar como está agora no arquivo.
    .stay = Manter
settings-changed = { $n ->
        [one] { $n } configuração mudada, ainda não salva
       *[other] { $n } configurações mudadas, ainda não salvas
    }
settings-changed-some = Há mudanças ainda não salvas
settings-defaults = Redefinir
    .tip = Deixar todas as configurações do shader como o autor pensou

settings-leave = Salvar as mudanças?
    .text = As configurações foram mudadas, mas ainda não foram salvas.
settings-leave-drop = Não salvar
settings-leave-stay = Ficar

settings-check = Confira o que vai mudar
    .text = Está tudo certo? Se algo mudou sem querer, aperte “Restaurar” ao lado.
settings-check-warn = Se um valor não servir, um mod ou shader pode quebrar e o jogo pode não abrir. Aí dá para desfazer em “{ history-title }”.
settings-check-wait = Espere uns segundos e olhe a lista: talvez algo tenha mudado sem querer
settings-check-back = Voltar às configurações
    .tip = Não salvar nada ainda
settings-check-keep = Restaurar
    .tip = Deixar como estava: { $value }
settings-check-new = Configuração nova: { $value }
settings-check-gone = Tirada do arquivo, era: { $value }
settings-check-text-only = Texto alterado em “{ $file }”.

settings-none = Este mod não tem arquivos de configuração que o Modivi saiba mudar.
settings-nothing-found = Nada encontrado.
settings-key-tip = No arquivo: { $key }
settings-tip-range = Pode ir de { $from } a { $to }
settings-tip-default = Padrão: { $value }
settings-default = Padrão
    .tip = Voltar ao que o mod pensou: { $value }
settings-on = ativado
settings-off = desativado
settings-more = Mostrar mais { $n }
settings-as-text = Como texto
    .tip = Mostrar o arquivo inteiro como está escrito e corrigir à mão
settings-as-list = Como lista
settings-file-gone = Este arquivo ainda não existe: o mod vai gravá-lo de novo quando o jogo abrir.
settings-locked = O Modivi não muda este arquivo: as letras nele estão gravadas do jeito antigo e se estragariam ao salvar.
settings-only-lists = Aqui só tem listas. Dá para corrigir abrindo o arquivo como texto.
settings-not-sure = O Modivi não entende este arquivo por completo: ele só pode ser alterado como texto, e o Modivi não vai procurar erros nele.
settings-text-ok = Sem erros
settings-text-bad = Erro na linha { $line }: { $why }.

settings-broken-title = Este arquivo está quebrado
settings-broken-text = Erro na linha { $line }: { $why }. Enquanto o arquivo estiver assim, o jogo pode não abrir.
settings-back-good = Voltar como estava
    .tip = Colocar a última cópia boa deste arquivo — o Modivi guarda essas cópias sozinho
settings-reset = Redefinir
    .tip = Mandar o arquivo para o backup: o mod vai gravá-lo de novo, do jeito certo, quando o jogo abrir.
settings-mend = Corrigir à mão

settings-why-empty = o arquivo está vazio
settings-why-cut = o arquivo acaba antes da hora, falta um colchete de fechamento
settings-why-quote = as aspas não foram fechadas
settings-why-comment = um comentário não foi fechado
settings-why-colon = falta dois-pontos depois do nome de uma configuração
settings-why-comma = falta uma vírgula entre duas configurações
settings-why-extra = tem algo sobrando depois do fim do arquivo
settings-why-odd = tem algo escrito que não dá para entender

settings-shader-none = Este shader não tem configurações próprias.
settings-shader-main = Principal
settings-shader-profile = Perfil
    .tip = Conjuntos prontos de configurações do autor do shader: dos mais rápidos aos mais bonitos
settings-shader-own = Personalizado

# In place of the lists when there is nothing in them.
settings-all-empty = Ainda não há configurações. Os mods criam os arquivos de configuração quando o jogo roda com eles.
settings-all-broken = Quebrados
settings-all-mods = Mods
settings-all-shaders = Shaders
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Arquivos do servidor
settings-all-other = Outros arquivos
    .text = Não deu para associar estes arquivos a um mod pelo nome.
settings-all-files = { $n ->
        [one] { $n } arquivo de configuração
       *[other] { $n } arquivos de configuração
    }
settings-all-broken-pill = quebrado

settings-rejected = Esse valor não é válido. Mantive o anterior.

## File navigation, sources and external changes
settings-unread = Não foi possível ler o arquivo. { $why }
settings-shader-new = O arquivo será criado ao salvar.
settings-invalid = Verifique o valor e o formato.
settings-source-mod = Arquivo de idioma do autor
settings-source-file = Comentário no arquivo
settings-source-key = O Modivi gerou o nome a partir da chave.
settings-source = Origem do nome
settings-tip-text = Dica do Modivi · Abra como texto para ver o arquivo com suas alterações.
settings-external = O arquivo mudou ou está indisponível. O rascunho continua nesta janela.
settings-initial = Ao abrir
settings-on-disk = No arquivo
settings-draft = Rascunho
settings-compare = Comparar versões
settings-take-disk = Descartar minhas alterações no arquivo
settings-keep-mine = Aplicar meus valores
settings-no-merge = Não é possível mesclar com segurança. Copie o texto necessário antes de descartar o rascunho.
settings-old-copy = A cópia válida pode ser anterior às últimas alterações. Confira antes de substituir o arquivo.
settings-files-changed = Arquivos editados · { $n }
settings-files-tip = Escolha os arquivos na próxima etapa. As outras alterações ficarão no editor.
