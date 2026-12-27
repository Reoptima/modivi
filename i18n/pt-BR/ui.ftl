ui-tag-beta = {" "}(beta)
ui-tag-alpha = {" "}(alfa)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } e mais { $rest }
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, atualizações: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = Fica disponível em { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = Espere mais { $n } { $n ->
        [one] segundo
       *[other] segundos
    }: o botão funciona quando a linha nele encher.
ui-waiting = Espere um pouco
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = { $n }%
ui-back-keys = Você também pode apertar Alt + seta para a esquerda ou o botão lateral “voltar” do mouse.

ui-failed-start = Não foi possível

ui-category-adventure = Aventura
ui-category-cursed = Estranho
ui-category-decoration = Decoração
ui-category-economy = Economia
ui-category-equipment = Equipamento
ui-category-food = Comida
ui-category-game-mechanics = Mecânicas de jogo
ui-category-library = Bibliotecas
ui-category-magic = Magia
ui-category-management = Gerenciamento
ui-category-minigame = Minijogos
ui-category-mobs = Criaturas
ui-category-optimization = Otimização
ui-category-social = Social
ui-category-storage = Armazenamento
ui-category-technology = Tecnologia
ui-category-transportation = Transporte
ui-category-utility = Utilidades
ui-category-worldgen = Geração de mundo

ui-sides-both-optional = no jogo; no servidor, se quiser
ui-sides-both = no jogo e no servidor
ui-sides-client = só no jogo: [mod do lado do cliente](term-client-mod)
ui-sides-server = só no servidor: [mod do lado do servidor](term-server-mod)
ui-sides-client-plain = só no jogo
ui-sides-server-plain = só no servidor

ui-count-millions = { $whole },{ $tenth } mi
ui-count-thousands = { $n } mil
ui-thousands = {"."}

ui-size-gb = { $whole },{ $tenth } GB
ui-size-mb = { $n } MB
ui-size-kb = { $n } KB

ui-day = { $day ->
        [1] 1º
       *[other] { $day }
    } de { $month ->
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
        [12] dezembro
       *[other] {""}
    }

ui-ago-now = agora mesmo
ui-ago-minutes = há { $n } { $n ->
        [1] minuto
       *[other] minutos
    }
ui-ago-hours = há { $n } { $n ->
        [1] hora
       *[other] horas
    }
ui-ago-days = há { $n } { $n ->
        [1] dia
       *[other] dias
    }

ui-files = { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }

ui-size-mb-tenths = { $whole },{ $tenth } MB
ui-retry = Tentar de novo
ui-details = Detalhes
ui-copy = Copiar

ui-wait-skip = Não esperar mais
    .tip = O botão vai funcionar na hora, e a pergunta continua. Dá para ativar a espera de novo em “{ setup-title }”.
