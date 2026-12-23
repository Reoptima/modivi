update-note = { $beta ->
        [0] Saiu uma nova versão do Modivi: { $version }
       *[other] Saiu uma versão beta do Modivi: { $version }
    }

update-note-open = Novidades
update-note-compact =
    { $note }
    { $button }

update-note-getting = Baixando o Modivi { $version }… { $percent }%

update-note-ready = O Modivi { $version } foi baixado e verificado

update-window = { $beta ->
        [0] Nova versão do Modivi: { $version }
       *[other] Nova versão beta do Modivi: { $version }
    }

update-window-have = Agora você tem a { $version }.

update-kicker = { $beta ->
        [0] Versão { $version }
       *[other] Versão beta { $version }
    }

update-news-none = Aqui não diz o que mudou.

update-go = Atualizar
    .tip = Vou baixar a nova versão do GitHub, verificar se ela está inteira e colocá-la no lugar desta. Esta fica guardada até a nova abrir.

update-later = Mais tarde

update-page = Página no GitHub
    .tip = Abrir esta versão no site do GitHub

update-beta = Esta é uma versão beta: está quase pronta, mas às vezes tem erros. Se algo quebrar, dá para baixar a versão anterior do GitHub.

update-no-file = Não há um arquivo pronto para o seu sistema aqui. Você pode pegá-lo na página do GitHub.

update-getting = Baixado { $done } de { $total }

update-cancel = { common-stop }

update-ready = Pronto: o Modivi { $version } está no lugar e verificado. Reiniciar agora?

update-ready-later = Se não for agora, esta versão abre sozinha na próxima vez que você iniciar o Modivi.

update-restart = Reiniciar
    .busy = Espere as mudanças terminarem

update-not-now = { update-later }

update-restarting = Abrindo o Modivi { $version }…

update-error-answer = o GitHub respondeu algo que eu não entendo

update-error-busy = o GitHub pede para esperar: há perguntas demais deste computador agora. Tente de novo daqui a uma hora

update-error-sums = esta versão não tem a lista para verificar o arquivo, e sem verificar eu não o coloco

update-error-damaged = o arquivo baixado não bate com o do GitHub: ele se estragou no caminho. Não mudei nada

update-error-folder = não tenho permissão para mudar arquivos na pasta onde o Modivi está. Baixe a versão desejada na página do GitHub e coloque-a no lugar desta

update-error-start = a versão baixada não abriu, então coloquei de volta a que você tinha

update-error-start-file = a versão baixada não abriu. A que você tinha está aqui: { $file }. Tire “.old” do nome dela e ela volta a funcionar

update-done = Pronto: agora você tem o Modivi { $version }

update-news-kicker = Novidades da { $version }

update-news-title = Novidades do Modivi

update-news-again = Você pode abrir este artigo de novo nas configurações.

update-news-ok = Entendi

update-back-title = Voltar para a versão estável { $version }?
update-back-stays = Seus mods, mundos, configurações e cópias ficam como estão. Tudo o que está em “{ history-title }” também poderá ser desfeito na { $version }.
update-back-not = O que só existe na versão beta não está na { $version }. O que você fez com isso fica; esses botões e páginas voltam quando sair uma nova versão estável.
update-back-queue = Primeiro termine ou descarte as mudanças que estão na fila: a { $version } pode não entendê-las.
update-back-go = Voltar para { $version }
    .tip = Vou baixá-la do GitHub, verificar se está inteira e colocá-la no lugar desta. Esta fica guardada até a outra abrir.

update-section = Atualizações do Modivi

update-auto = Avisar sobre novas versões do Modivi

update-auto-hint = Uma vez por dia pergunto ao GitHub se saiu uma nova versão. Só baixo se você mesmo clicar em “Atualizar”.

update-betas = Oferecer também as versões beta do Modivi
update-betas-hint = As betas estão quase prontas, mas às vezes têm erros. Sem a marca, só ofereço versões estáveis.
update-betas-stays = O Modivi vai ficar nesta versão beta até sair uma versão estável mais nova.
update-back = Voltar para a estável { $version }
    .tip = Primeiro digo o que muda e pergunto
update-back-any = Voltar para a versão estável

update-version = { $beta ->
        [0] Você tem a versão { $version }.
       *[other] Você tem a versão beta { $version }.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Versão do Modivi: { $version }
       *[other] Versão do Modivi: { $version } (beta)
    }
    .tip = Abrir “{ update-section }”
update-check = Verificar agora
    .tip = Perguntar ao GitHub se há uma nova versão

update-found = { $beta ->
        [0] Saiu a versão { $version }: ver as novidades
       *[other] Saiu a versão beta { $version }: ver as novidades
    }

update-latest = Você tem a versão mais nova.

update-latest-stable = Ainda não há uma versão estável mais nova.

update-news-open = Novidades da versão { $version }

update-check-failed = Não deu para verificar: { $error }
