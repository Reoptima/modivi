# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Este mundo está na pasta de outro jogo. Escolha esse jogo no Modivi e as cópias dele vão aparecer aqui.

## A copy made now
copies_view-make = Copiar o mundo agora
# "backups": the folder's own name, as it is.
copies_view-make-where = Uma cópia é um único arquivo na pasta “backups”: o próprio jogo também guarda as dele lá.
copies_view-make-game = O jogo está aberto. Feche-o e dá para copiar.
# $error: why, a small letter first.
copies_view-make-cannot = Não vai dar para copiar: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Vai ocupar até { $need }; o disco tem { $free } livres.
copies_view-make-need = Vai ocupar até { $need }.
copies_view-make-go = Fazer uma cópia
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Falta espaço: são necessários { $need }, e o disco tem { $free } livres. Libere mais { $lack }.

## While it goes. $got, $all: sizes
copies_view-waits = Começo quando terminar as outras tarefas
copies_view-paused = O trabalho está em pausa
copies_view-paused-note = Começo quando você fechar esta janela e clicar em “{ queue-go-on }” lá em cima.
copies_view-starts = Começando…
copies_view-waits-game = Feche o jogo e eu começo
copies_view-copying = Copiando o mundo: { $got } de { $all }
copies_view-copying-note = Pode fechar esta janela: a cópia termina sozinha. Não abra o jogo ainda, senão a cópia para.
copies_view-checking = Conferindo se a cópia está inteira
copies_view-putting = Trazendo o mundo de volta: { $got } de { $all }
copies_view-putting-note = Pode fechar esta janela: o mundo volta sozinho. Não abra o jogo ainda, senão o mundo fica como está agora.

## The copies there are
copies_view-reading = Vendo quais cópias existem…
# A number stands after it.
copies_view-list = Cópias deste mundo
copies_view-none = Nenhuma por enquanto. As cópias feitas no próprio jogo também vão aparecer aqui.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Hoje, { $time }
        [1] Ontem, { $time }
       *[other] { $when }
    }
copies_view-broken = O arquivo está danificado ou não foi gravado até o fim: não dá para trazer o mundo de volta com ele
copies_view-folder = Mostrar o arquivo da cópia
# For a screen reader: which copy the button is of.
copies_view-folder-name = Mostrar o arquivo da cópia: { $when }
copies_view-back = Trazer de volta…
copies_view-back-name = Trazer o mundo de volta da cópia: { $when }
copies_view-drop = Apagar a cópia
copies_view-drop-name = Apagar a cópia: { $when }
copies_view-note = Para apagar várias cópias de uma vez, inclusive de outros mundos, use a lista de todas as cópias.
    .link = Abrir a lista

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Trazer o mundo “{ $world }” de volta da cópia?
copies_view-ask-now = Agora
copies_view-ask-then = Depois
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Você jogou hoje às { $time }
        [1] Você jogou ontem às { $time }
       *[other] Você jogou em { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Como hoje às { $time }
        [1] Como ontem às { $time }
       *[other] Como em { $when }
    }
copies_view-ask-lost = Tudo o que foi feito no mundo depois de { $when } vai sumir dele: construções novas, itens, terra explorada.
copies_view-ask-same = O mundo não mudou desde então: agora está igual ao da cópia.
copies_view-ask-backup = O mundo atual vai inteiro para o backup. Se mudar de ideia, traga-o de volta em “{ history-title }”.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = O mundo não está no jogo
copies_view-ask-appears = O mundo vai aparecer de novo na lista de mundos do jogo. Se mudar de ideia, desfaça isso em “{ history-title }”.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = A cópia é do Minecraft { $mc }, e o jogo agora é { $now }. Abra este mundo no { $mc }: uma versão mais antiga vai abri-lo com perdas ou nem vai abrir.
copies_view-ask-older = A cópia é do Minecraft { $mc }, e o jogo agora é { $now }. Quando você abrir o mundo, o jogo vai convertê-lo para { $now }. A cópia em si não muda.
copies_view-ask-stays = A cópia fica no lugar e dá para usar de novo.
copies_view-ask-room = São necessários { $need } no disco, há { $free } livres.
copies_view-ask-close = Antes disso, feche o jogo.
copies_view-ask-go = Trazer o mundo de volta
