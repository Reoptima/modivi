no_window-title = O Modivi não abriu
no_window-text =
    O Modivi não conseguiu abrir a janela. Quase sempre é a placa de vídeo: a janela é desenhada com OpenGL, que vem com o driver dela.

    1. Atualize o driver da placa de vídeo (Intel, AMD ou NVIDIA).
    2. Se você se conectou a este computador remotamente ou o Modivi está em uma máquina virtual, abra-o direto no computador.

    Texto do erro: { $error }

no_window-why = A janela do Modivi é desenhada com OpenGL ou, se ele não funciona, com Direct3D. Os dois vêm com o driver da placa de vídeo. Aqui nenhum dos dois iniciou.
no_window-do-update = Atualize o driver da placa de vídeo e reinicie o computador. O driver novo está no site da { $maker } e, para um notebook, também no site do fabricante dele.
no_window-do-update-any = Atualize o driver da placa de vídeo e reinicie o computador. O driver novo está no site do fabricante da placa ou do computador.
no_window-do-install = A placa de vídeo { $maker } está sem o driver dela: o Windows desenha com um driver básico, e o OpenGL dele é antigo demais. Instale o driver do site da { $maker } e reinicie o computador.
no_window-do-broken = O Windows informa que a placa de vídeo não está funcionando (código { $code }). O motivo está no Gerenciador de Dispositivos, nas propriedades da placa. O que mais costuma ajudar é reinstalar o driver dela e reiniciar o computador.
no_window-do-remote = Você se conectou a este computador remotamente, e assim o OpenGL muitas vezes não funciona. Abra o Modivi direto no computador.
no_window-do-machine = O Modivi está em uma máquina virtual ({ $machine }), e a placa de vídeo dela não oferece o OpenGL necessário. Ative a aceleração 3D nas configurações da máquina ou abra o Modivi em um computador comum.
no_window-do-again = Agora o OpenGL está respondendo. Abra o Modivi de novo. Se a janela ainda não aparecer, atualize o driver da placa de vídeo.
no_window-card = Placa de vídeo: { $name }, driver { $version } de { $day }/{ $month }/{ $year }
no_window-card-bare = Placa de vídeo: { $name }
no_window-error = Erro do Windows: { $said } ({ $call }, { $code })
no_window-error-none = O Windows não informou o motivo ({ $call })
no_window-error-old = OpenGL aqui: { $version }. O Modivi precisa da versão 2.0 ou mais nova.
no_window-error-other = Texto do erro: { $error }
no_window-site = Abrir o site da { $maker }
no_window-copy = Copiar
no_window-copied = Texto copiado.
