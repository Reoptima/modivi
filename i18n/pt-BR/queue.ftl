queue-more = Detalhes
queue-go-on = Continuar
    .tip = Faço o que falta e continuo os downloads começados de onde pararam.
queue-pause-tip = Paro o trabalho: o que foi baixado fica, e dá para continuar quando quiser — os downloads seguem de onde pararam.
queue-line-reading = Verificando o jogo…
queue-line-pack = Vendo o que tem no modpack…
queue-line-getting = Baixando { $first } · { $mb }
queue-line-getting-two = Baixando { $first } e { $second } · { $mb }
queue-line-getting-more = Baixando { $first } e mais { $n } · { $mb }
queue-line-mb = { $got } de { $size }
queue-line-parts = em partes
    .tip = “{ setup-parts }” está ativado: aqui os downloads travavam, então os arquivos vêm em partes pequenas. É mais lento, mas chega. Dá para desativar em “{ setup-title }”.
queue-line-doing = { $task }…
queue-line-checking = Verificando como ficou…
queue-line-pausing = Pausando…
queue-line-paused = Pausado: { $task }
queue-line-paused-mb = Pausado: { $task } · { $mb }
queue-line-game = Feche o jogo e eu termino: { $task }
queue-line-launcher = Feche o launcher do Minecraft e eu termino: { $task }
queue-line-offline = A internet caiu. Continuo sozinho quando ela voltar
queue-line-more = mais { $n } na fila
queue-line-play = depois abro o jogo
queue-line-done = Pronto: { $task }
queue-line-failed = Não deu certo: { $n } de { $total }
queue-line-decide = { $n ->
    [1] Uma tarefa espera sua decisão
   *[other] Esperando sua decisão: { $n }
}
queue-title = Andamento
queue-decide = Você decide
queue-now = Agora: { $task }
queue-now-paused = Pausado: { $task }
queue-cancel-rest = Cancelar o resto
    .tip = O que já foi instalado fica; o resto eu não faço. Dá para desfazer em “{ history-title }”.
queue-next = Depois
queue-done = Pronto
queue-remove = Tirar da fila
queue-button-named = { $button }: “{ $task }”
queue-parts = Baixar em partes
queue-pace-finding = Procurando o tamanho de parte que funciona nesta rede.
queue-pace-small = Esta rede interrompe downloads longos, então os arquivos chegam em partes pequenas. É mais lento, mas chegam.
queue-pace-few = A rede fica lenta quando muitas partes chegam ao mesmo tempo, então chegam menos juntas. É mais lento, mas chegam.
queue-pace-usual = A rede está funcionando normalmente: as partes são grandes e a velocidade é a de sempre.
queue-undo = Desfazer
queue-space = Espaço em disco
queue-stopped = parado
queue-stopped-left = parado, { $n ->
        [1] falta { $n } mudança
       *[other] faltam { $n } mudanças
    }
queue-in-game = em “{ $game }”
queue-files-wait = e mais { $n } { $n ->
    [one] arquivo esperando
   *[other] arquivos esperando
}
queue-steps = Feito: { $done } de { $total }
queue-old-stay = Até as versões novas chegarem, as antigas ficam: o jogo funciona como antes.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Instalar mesmo assim
    .tip = Os arquivos novos entram mesmo com este problema. Depois dá para desfazer tudo.
queue-hint = Você pode instalar mais: o novo entra na fila. Tudo pode ser desfeito em “{ history-title }”.
queue-paused-hint = Na pausa nada se perde: o que foi baixado fica, e “{ queue-go-on }” segue de onde parou. Dá para jogar enquanto isso: as versões antigas estão no lugar.
queue-in-queue = Na fila
queue-getting-pct = Baixando, { $pct }%
queue-went = Pronto
queue-not-got = Não deu certo
queue-close = Ainda não está tudo instalado
queue-close-state = Feito: { $done } de { $total }{ $more ->
    [0] .
   *[other] , e mais { $more } na fila.
}
queue-close-note = Se fechar agora, o que está pronto fica. O Modivi vai oferecer instalar o resto quando você abrir de novo.
queue-close-beside = O jogo novo ainda não foi copiado. Se fechar agora, ele não vai aparecer: depois será preciso instalar ao lado de novo. O jogo antigo não muda.
queue-close-new = A nova instalação ainda não está no launcher. Se fechar agora, ela não vai aparecer: será preciso instalar o modpack de novo.
queue-close-wait = Esperar
queue-close-now = Fechar agora
queue-left = Da última vez, nem tudo foi instalado
queue-left-note = { $n ->
    [1] Falta { $n } mudança
   *[other] Faltam { $n } mudanças
}. Dá para instalar o resto agora.
queue-left-go = Instalar o resto
queue-left-no = Não, obrigado
queue-left-unmade = A instalação “{ $name }” ainda não existe: da última vez, o Modivi foi fechado antes de criá-la.
queue-left-make = Instalar
queue-task-in = { $task } (para “{ $game }”)
queue-line-in = { $what } (para “{ $game }”)
queue-line-stopped = Parado: { $task }
queue-line-server = Pare o servidor e eu termino: { $task }

queue-journal-error = As alterações foram feitas, mas não foi possível salvar o registro normal. Confira a cópia em “{ history-title }”.

queue-line-copying = Copiando o mundo “{ $world }” · { $mb }
queue-line-copying-first = { $task }: copiando “{ $world }” · { $mb }
queue-line-putting = Trazendo o mundo “{ $world }” de volta · { $mb }
queue-copies-first = Só começo a mudar o carregador e os mods quando todas as cópias estiverem prontas e conferidas.
queue-pause-copies = As cópias prontas ficam; a que está pela metade recomeça do zero.
queue-copies-beside = O jogo antigo não muda: só tiro cópias dele.
queue-pause-beside = O que já foi copiado não fica guardado: depois recomeço a cópia do zero.
