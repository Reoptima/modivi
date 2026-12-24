# «Поставить «N»?»: the window updates have, for new mods (screens/installing.rs). Words both have are in updating.ftl,
# where $what is new or old.
installing-title = Instalar “{ $name }”?
# The button when something is updated too.
installing-and-update = Instalar e atualizar
# The check is switched off, or did not work out.
installing-unchecked = Não verifiquei se isto funciona com os seus mods nem o que mais entra junto.
# $list: a mod and why, several joined.
installing-lost = Não dá para instalar: { $list }
# On the right, under the name of a mod here. $names: new mods, each in quotes, then "and 3 more".
installing-holds = impede instalar { $names }
# The button under it. $name: the mod in the way.
installing-off = Desativar { $name } e instalar
# On the right, where something here would have to change: another version of the same mod that needs nothing changed.
installing-other-looking = Procurando uma versão que não exija mudar nada…
# Under that version's name, small.
installing-other = combina com seus mods: não é preciso atualizar nem desativar nada
# $date: the day it came out; $year: the year, or "this".
installing-other-date = { $year ->
        [this] lançada em { $date }
       *[other] lançada em { $date } de { $year }
    }
installing-other-take = Usar esta versão
# $n: how many versions were looked at.
installing-other-none = Também olhei outras versões do mod ({ $n }): nenhuma serve se tudo ficar como está.
# In the question about that version, and the button back to the one there was before.
installing-other-picked = Esta versão foi escolhida para não mudar seus mods.
installing-other-back = Voltar à versão anterior
