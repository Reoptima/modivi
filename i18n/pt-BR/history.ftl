history-title = O que o Modivi mudou
history-hint = Toda mudança pode ser desfeita: os arquivos antigos esperam em cópias.
history-reading = Lendo o que mudou…
# The list is empty. A mod switched off is not in it (its switch turns it back), so it is not said that nothing changed.
history-empty = Aqui ainda não há mudanças para desfazer.

history-total = As cópias ocupam { $size }

history-free = Liberar espaço…
    .tip = Abre “Espaço em disco”: lá dá para apagar de uma vez todas as cópias com mais de um mês
history-folder = Abrir a pasta das cópias


history-meta = { $when } · { $ago }

history-meta-size = { $when } · { $ago } · { $size }
history-shared = arquivos em comum com o registro de { $when } — ocupam espaço uma vez só

history-what-exactly = O que exatamente: { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }
history-old = registro antigo: os arquivos tirados voltam, mas as versões novas ficam — o que sobrar, a página “Meu jogo” avisa depois
history-ai = Feito pela IA
history-undo = Voltar como estava

history-delete-tip = Apagar a cópia para sempre. Depois não dá mais para desfazer esta mudança.
# For a screen reader: the two buttons of each entry, told apart by the entry's headline ($what).
history-undo-name = { history-undo }: { $what }
history-delete-name = Apagar a cópia para sempre: { $what }


history-step-on = ativado { $file }
history-step-off = desativado { $file }
history-step-replaced = trocado { $file }

history-step-swapped = { $old }, no lugar dele { $new }
history-step-removed = tirado { $file }
history-step-added = adicionado { $file }



history-files = { $act ->
        [updated] Atualizado
        [added] Instalado
        [removed] Tirado
        [off] Desativado
        [on] Ativado
       *[changed] Mudado
    }: { $what }

history-trim = Aparo do mundo “{ $world }”

history-settings = Configurações de mods mudadas: { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }
history-options = Opções do jogo mudadas
# Settings changed, saying whose and which: $what is history-what-settings-of, -named or history-what-options-of.
history-settings-said = Alterado: { $what }
history-launcher = Instalação do jogo no launcher mudada

history-world = { $act ->
        [added] Mundo “{ $name }” adicionado
        [removed] Mundo “{ $name }” tirado
       *[changed] Mundo “{ $name }” trazido de volta da cópia
    }

history-mixed = { $n } { $n ->
        [1] arquivo mudado
       *[other] arquivos mudados
    }: { $parts }

history-undone = Voltou como estava: { $what }



history-what-files = { $kind ->
        [mod] { $n } { $n ->
            [1] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [1] pacote de recursos
           *[other] pacotes de recursos
        }
        [shader] { $n } { $n ->
            [1] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [1] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [1] pacote de dados
           *[other] pacotes de dados
        }
    }
# The same with the first few by name. $names: their names, joined, with «и ещё N» when there are more.
history-what-files-named = { $kind ->
        [mod] { $n } { $n ->
            [1] mod
           *[other] mods
        }
        [pack] { $n } { $n ->
            [1] pacote de recursos
           *[other] pacotes de recursos
        }
        [shader] { $n } { $n ->
            [1] shader
           *[other] shaders
        }
        [plugin] { $n } { $n ->
            [1] plugin
           *[other] plugins
        }
       *[datapack] { $n } { $n ->
            [1] pacote de dados
           *[other] pacotes de dados
        }
    } — { $names }

history-what-file = { $kind ->
        [mod] mod
        [pack] pacote de recursos
        [shader] shader
        [plugin] plugin
       *[datapack] pacote de dados
    } “{ $name }”

history-what-settings = configurações de mods: { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }
history-what-options = opções do jogo
history-what-launcher = instalação do jogo no launcher

history-what-world = mundo “{ $name }”

history-what-mixed = { $n } { $n ->
        [1] arquivo
       *[other] arquivos
    }: { $parts }

history-part-mods = mods
history-part-packs = pacotes de recursos
history-part-shaders = shaders
history-part-datapacks = pacotes de dados
history-part-plugins = plugins
history-part-worlds = mundos
history-part-settings = configurações de mods
history-part-options = opções do jogo
history-part-launcher = launcher
history-part-other = outros arquivos



history-undo-what = { $what } — { $ago }
history-undo-note = Os arquivos que apareceram depois desta mudança não serão apagados: também vão para uma cópia, e dá para desfazer isso.



history-delete-ask = Apagar a cópia para sempre — { $size }?
    .text = Os mods, mundos e configurações em si não mudam. Mas esta mudança não vai mais poder ser desfeita.
history-delete-shared = Apagar a cópia para sempre — libera { $size }?
    .text = Parte dos arquivos dela também está no registro de { $when }: lá eles ficam, e esse registro ainda pode ser desfeito. Os mods, mundos e configurações em si não mudam, mas esta mudança não vai mais poder ser desfeita.
history-delete-go = { common-delete-forever }

history-unfinished = não terminado: o Modivi foi fechado no meio das mudanças. “{ history-undo }” também remove o que já tinha sido instalado.

history-bulk-hint = — marque algumas para voltar várias de uma vez ou apagar as cópias delas

history-bulk-undo = Voltar como estava ({ $n })
    .tip = Voltar as mudanças marcadas uma por uma, da mais nova para a mais antiga

history-bulk-delete = Apagar cópias ({ $n })
    .tip = Apagar para sempre as cópias das mudanças marcadas. Depois não dá mais para desfazer essas mudanças.

history-undo-many = Desfazer { $n } { $n ->
        [one] mudança
       *[other] mudanças
    }?
    .note = Elas serão desfeitas uma por uma, da mais nova para a mais antiga. Se uma não for desfeita por completo, não vou mexer nas outras, para não misturar os arquivos. Os arquivos que apareceram depois dessas mudanças não serão apagados: também vão para cópias.

history-undo-task = Voltar como estava: { $what }

history-delete-many = Apagar para sempre as cópias de { $n } { $n ->
        [one] mudança
       *[other] mudanças
    } e liberar { $size }?
    .text = Seus mods, mundos e configurações não mudam. Mas não vai dar mais para desfazer essas mudanças.
    .shared = Alguns dos arquivos delas também estão em outras entradas: lá eles ficam, e essas entradas ainda podem ser desfeitas. Seus mods, mundos e configurações não mudam, mas não vai dar mais para desfazer essas mudanças.

history-newer-change = Alguns arquivos mudaram de novo. Restaurar só a cópia antiga pode deixar duas versões no jogo.

history-instance-limit = A instalação sairá do Modrinth App. Desfazer novamente restaura apenas os arquivos.

## What a batch said of itself (written with it): its changes with versions, and why
# $name: a mod, pack or loader; $from, $to: its versions before and after.
history-said-version = { $name } de { $from } para { $to }
# The game's memory in GB, before and after.
history-said-memory = memória do jogo de { $from } para { $to } GB
# Whose settings changed: $names, the mods (or shader packs) by name, «Sodium, Iris».
history-what-settings-named = configurações de { $names }
# One mod's settings changed: $name, the mod; $what, its settings (history-said-setting), the first few.
history-what-settings-of = configurações de { $name } — { $what }
# The game's own settings (options.txt) changed: $what, as in history-what-settings-of.
history-what-options-of = opções do jogo — { $what }
# One setting with its value before and after. $name: as the settings editor shows it.
history-said-setting = { $name }: { $from } → { $to }
# The game's own setting «simulationDistance» in options.txt, by its name in the game.
history-option-simulation = Distância de simulação
# A version taken back to an earlier one. $what: which (history-said-version, joined).
history-rolled-back = Versões anteriores de volta: { $what }
# The problems the change mended, as the window told them then. $why: them, joined.
history-why = Por quê: { $why }
