# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Resumo do mundo
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to } de { $year }
       *[no] { $from } de { $since } – { $to } de { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $n ->
        [one] progresso
       *[other] progressos
    } { $mods ->
        [yes] no jogo e nos mods
       *[no] no jogo
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minutos no mundo
           *[hours] Horas no mundo
        }
        [way] Distância percorrida
        [foot] A pé
        [swum] Nadando
        [elytra] Com élitros
        [horse] A cavalo
        [boat] De bote
        [rail] De carrinho de mina
        [mined] Blocos minerados
        [diamonds] Minério de diamante minerado
        [mobs] Criaturas derrotadas
        [deaths] Mortes
        [jumps] Saltos
        [bred] Animais acasalados
        [fish] Peixes pescados
        [trades] Trocas com aldeões
       *[slept] Noites na cama
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] minuto no mundo
               *[other] minutos no mundo
            }
           *[hours] { $n ->
                [one] hora no mundo
               *[other] horas no mundo
            }
        }
        [way] { $unit ->
            [km] km percorridos
           *[m] m percorridos
        }
        [foot] { $unit ->
            [km] km a pé
           *[m] m a pé
        }
        [swum] { $unit ->
            [km] km nadando
           *[m] m nadando
        }
        [elytra] { $unit ->
            [km] km com élitros
           *[m] m com élitros
        }
        [horse] { $unit ->
            [km] km a cavalo
           *[m] m a cavalo
        }
        [boat] { $unit ->
            [km] km de bote
           *[m] m de bote
        }
        [rail] { $unit ->
            [km] km de carrinho de mina
           *[m] m de carrinho de mina
        }
        [mined] { $n ->
            [one] bloco minerado
           *[other] blocos minerados
        }
        [diamonds] { $n ->
            [one] minério de diamante minerado
           *[other] minérios de diamante minerados
        }
        [mobs] { $n ->
            [one] criatura derrotada
           *[other] criaturas derrotadas
        }
        [deaths] { $n ->
            [one] morte
           *[other] mortes
        }
        [jumps] { $n ->
            [one] salto
           *[other] saltos
        }
        [bred] { $n ->
            [one] animal acasalado
           *[other] animais acasalados
        }
        [fish] { $n ->
            [one] peixe pescado
           *[other] peixes pescados
        }
        [trades] { $n ->
            [one] troca com aldeões
           *[other] trocas com aldeões
        }
       *[slept] { $n ->
            [one] noite na cama
           *[other] noites na cama
        }
    }

## The window: what is on the picture

recap-numbers = Números
recap-numbers-none = O jogo ainda não contou nada deste jogador. Os números aparecem depois dos primeiros minutos no mundo.
recap-feats-none = Este jogador ainda não tem progressos.
# Over the list. $most: no more find room on the picture.
recap-picked = { $n } de { $most } escolhidos
recap-picked-all = { $most } de { $most } escolhidos, não cabe mais
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Fundo
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Casa
        [start] Ponto de nascimento
        [loved] Lugar favorito
        [last] Último lugar
       *[map] Mapa
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] perto da sua cama
           *[no] perto da cama do jogador
        }
        [start] onde o mundo começa
        [last] { $you ->
            [yes] onde você saiu do mundo
           *[no] onde o jogador saiu do mundo
        }
        [map-home] de cima, em volta da casa
       *[map] de cima
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] onde você ficou mais tempo
       *[no] onde se passou mais tempo
    }
recap-own = Escolher uma vista…
recap-own-about = abrir o mundo e achar uma
recap-shot = Captura de tela…
recap-shot-about = feita no jogo (F2)
# The same place from another side.
recap-other = Outro ângulo
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Nascer do sol
        [day] Dia
        [dusk] Pôr do sol
       *[night] Noite
    }
# For a screen reader: the button above.
recap-hour-is = Hora do dia: { $hour }
recap-looking = Procurando uma vista bonita…
recap-drawing = Desenhando a vista…
recap-no-3d = A placa de vídeo não consegue desenhar este mundo em 3D, então o fundo pode ser o mapa ou uma captura de tela.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Não foi possível abrir esta captura: { $error }
recap-shot-kind = não é uma imagem PNG ou JPG
recap-shot-big = a imagem é grande demais
# The title of the system's window that picks a file.
recap-shot-pick = Captura de tela

## Finding a view oneself, in the world's 3D map

recap-own-hint = Ache uma vista de que você goste. Na imagem vai aparecer o que está dentro da moldura.
recap-own-take = Usar esta vista
recap-own-leave = Voltar sem ela

## Done with it

recap-copy = Copiar
recap-copied = Imagem copiada: você pode colar em um chat.
recap-save = Salvar imagem
# $file: the picture's name.
recap-saved = A imagem está em “Downloads”: { $file }
recap-save-failed = Não foi possível salvar a imagem: { $error }
recap-show = Mostrar na pasta
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Imagem. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Resumo do mundo
