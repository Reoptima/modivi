mcp-title = Apps de IA
mcp-about = O Claude, o ChatGPT ou outra IA neste computador vai poder trabalhar com seus mods pelo Modivi. O Modivi não tem uma IA própria.
mcp-tools = Deixar a IA perguntar ao Modivi
    .hint = Ela vai ver os mods, os problemas, os crashes, as configurações e os nomes dos mundos.
mcp-deeds = Pode mudar o jogo
    .hint = Instalar, atualizar e desativar mods, mudar configurações. Antes ela mostra um plano.
mcp-alone = Fazer na hora, sem o botão “{ mcp-plan-yes }”
    .hint = A IA decide sozinha. Dá para voltar como estava em “{ history-title }”.
mcp-private = As respostas do Modivi vão para a IA que você conectar.
    .hint = O Modivi tira delas seu nome de usuário, seu nick, as pastas, os endereços dos servidores e o chat.
mcp-past = As caixas valem para o que a IA faz pelo Modivi.
    .hint = Se ela tiver acesso próprio aos arquivos do computador, também pode mudar o jogo sem o Modivi. O Modivi não consegue desfazer essas mudanças.
mcp-connect-open = Conectar…
mcp-history = O que a IA mudou
mcp-moved = O Modivi agora está em outro lugar, e a IA não vai encontrá-lo. Conecte-a de novo.
mcp-connect = Conectar uma IA
mcp-connect-needs = É preciso um aplicativo neste computador: pelo navegador ou pelo celular não funciona.
mcp-connect-place = A IA vai abrir o Modivi de onde ele está agora, e essa pasta pode ser limpa um dia. Mova primeiro o Modivi para um lugar permanente.
mcp-connect-drag = O Modivi foi aberto de um lugar temporário, e depois a IA não vai encontrá-lo ali. Arraste o Modivi para a pasta “Aplicativos” e abra-o de lá.
mcp-claude = Claude
mcp-claude-about = O Claude vai abrir a página do Modivi: clique nela em “Instalar”. Ele mostra o aviso vermelho em toda extensão que vem de um arquivo.
mcp-claude-connect = Conectar ao Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = O ChatGPT vai abrir a página do Modivi: clique nela em “Conectar”. O Codex é conectado junto.
mcp-chatgpt-again = Se o Modivi já estiver lá, remova-o primeiro e depois conecte: senão o ChatGPT vai continuar abrindo o Modivi do lugar antigo.
mcp-chatgpt-connect = Conectar ao ChatGPT
mcp-connect-shown = A página do Modivi está aberta no { $app }.
mcp-connect-none = O aplicativo { $app } não foi encontrado neste computador.
mcp-connect-failed = Não deu para abrir a página do Modivi no { $app }.
mcp-other = Outro aplicativo
mcp-other-about = Qualquer um que saiba conectar programas por MCP: LM Studio, Claude Code.
mcp-other-copy = Copiar a configuração
mcp-other-copied = Copiado. Cole nas configurações do aplicativo.
mcp-connect-then = Depois escreva para a IA com palavras comuns, por exemplo: “Veja pelo Modivi por que o jogo dá crash e conserte”.
mcp-connect-age = Cada IA tem suas próprias regras de idade
mcp-page = Seu Minecraft: Java Edition: mods, crashes e configurações. Só muda alguma coisa se você permitir no Modivi.
mcp-page-short = Mods, crashes e configurações do Minecraft: Java Edition
mcp-alone-ask = Deixar a IA decidir sozinha?
mcp-alone-does = Ela vai instalar, atualizar e desativar mods e mudar configurações na hora, sem perguntar. Os mods vêm só do Modrinth, e os arquivos antigos ficam nas cópias.
mcp-alone-risk = Uma IA pode errar ou acreditar no que alguém escreveu na página de um mod. Ela não vai poder apagar para sempre nem mudar os mundos, e um mod novo e pouco conhecido vai esperar o seu clique mesmo assim.
mcp-alone-yes = Permitir
mcp-plan = { $n ->
        [one] A IA sugere { $n } mudança
       *[other] A IA sugere { $n } mudanças
    }
mcp-plan-reads = A IA sugere mudanças
mcp-plan-reading = Verificando o que vai acontecer…
mcp-plan-back = A IA pede para voltar como estava
mcp-plan-from = { $app } · { $ago } · jogo { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = IA
mcp-plan-words = As palavras dela, o Modivi não verificou:
mcp-plan-changed = Os arquivos do jogo mudaram nesse meio-tempo, então o plano foi calculado de novo. Dê mais uma olhada.
mcp-plan-yes = Aplicar
mcp-plan-no = Recusar
mcp-do = { $act ->
        [update] Atualizar { $name }
        [older] Voltar para a versão anterior de { $name }
        [add] Instalar { $name }
        [on] Ativar { $name }
        [off] Desativar { $name }
        [remove] Tirar { $name }
       *[copy] Copiar o mundo “{ $name }”
    }
mcp-do-settings = Configuração do mod “{ $name }”
mcp-do-options = Configuração do jogo
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · do Modrinth
mcp-how-worlds = Há blocos ou itens dele { $place }: { $lost ->
        [off] sem ele, vão sumir
       *[older] com a versão mais antiga, parte deles vai sumir
    }. { $copy ->
        [made] { $n ->
            [1] O Modivi copia este mundo antes.
           *[other] O Modivi copia estes mundos antes.
        }
       *[there] { $n ->
            [1] Já existe uma cópia deste mundo.
           *[other] Já existem cópias destes mundos.
        }
    }
mcp-wait-copy = Não dá para copiar o mundo “{ $world }”: { $why }
mcp-wait-room = Faltam { $lack } para as cópias dos mundos.
mcp-wait-unread = Não deu para ler o arquivo de “{ $name }” { $version }, então não se sabe se ele combina com os outros mods.
mcp-wait-new = “{ $name }” é um mod novo e pouco conhecido: { $loads ->
        [one] { $loads } download
       *[other] { $loads } downloads
    }, { $days ->
        [one] { $days } dia
       *[other] { $days } dias
    } no Modrinth.
mcp-task = { $n ->
        [one] Plano da IA: { $n } mudança
       *[other] Plano da IA: { $n } mudanças
    }
mcp-task-back = Desfazer o que a IA mudou
mcp-failed = O plano da IA não deu certo, nada foi mudado
mcp-failed-back = Não deu para desfazer as mudanças da IA
mcp-did = { $n ->
        [one] A IA fez { $n } mudança
       *[other] A IA fez { $n } mudanças
    }
mcp-did-words = { $ago } · palavras dela: “{ $why }”
mcp-did-copied = { $n ->
        [1] Mundo copiado: { $names }
       *[other] Mundos copiados: { $names }
    }
mcp-did-fine = O Modivi verificou o jogo depois disso: nenhum problema.
mcp-did-seen = Entendi
mcp-did-undo = Voltar como estava
mcp-did-more = e mais { $n }
