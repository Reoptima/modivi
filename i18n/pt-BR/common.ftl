common-quote = “{ $text }”
common-list-sep = {", "}

common-close = Fechar

common-cancel = Cancelar

common-back = Voltar

common-stop = Parar
common-pause = Pausar

common-beta = Beta
    .text = Esta seção é nova: funciona, mas ainda está mudando e pode ter erros.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Ordem
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Saiba mais

common-memory-unknown = Não foi possível saber quanta memória o computador tem.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] “Instalar cliente” (“Install client”)
       *[other] “Install client”
    }
common-install-server = { $loader ->
        [NeoForge] “Instalar servidor” (“Install server”)
       *[other] “Install server”
    }

common-group-off = Você tem, mas estão desativados — ativar

common-close-game-first = Feche o jogo primeiro: ele reescreve as próprias configurações quando fecha.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Como no computador
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = de { $from } para { $to }

common-bulk-all = Escolher todos

common-bulk-picked = Escolhidos: { $n }

common-bulk-clear = Limpar a escolha

# Undo or delete a backup that is no longer there.
common-backup-missing = Esta cópia não está disponível. Talvez ela tenha sido excluída ou a alteração já tenha sido desfeita.

# Gallery and mod screenshots.
common-picture = Imagem { $n } de { $total }

# Shared action on two pages.
common-delete-forever = Apagar para sempre

# Shared action on two pages.
common-check-again = Verificar de novo
