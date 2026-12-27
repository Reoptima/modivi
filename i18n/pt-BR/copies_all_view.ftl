# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Mostrar as cópias
copies_all_view-hide = Recolher
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = As cópias de mundos ocupam mais { $size }.
copies_all_view-about = Com uma cópia dá para trazer um mundo de volta se algo acontecer com ele. Marque as que não são mais necessárias.
copies_all_view-none = Ainda não há cópias de mundos. Dá para fazer uma na janela do mundo, na aba “{ world-tab-copies }”.
copies_all_view-extra = Selecionar todas, menos as mais novas
copies_all_view-delete = Apagar as selecionadas
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } cópia
       *[other] { $n } cópias
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Todas as cópias do mundo “{ $world }”
copies_all_view-tick-copy = Cópia do mundo “{ $world }”: { $when }
copies_all_view-folder-name = Mostrar o arquivo da cópia do mundo “{ $world }”: { $when }
copies_all_view-back-name = Trazer o mundo “{ $world }” de volta da cópia: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = jogo
# Marks of a copy.
copies_all_view-newest = a mais nova
copies_all_view-only = a única
copies_all_view-before = antes da passagem para { $mc }
    .tip = Fiz esta cópia antes de o jogo passar para { $mc }. Com ela dá para desfazer a passagem junto com o mundo.
copies_all_view-broken = danificada
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Cópia completa e { $n ->
        [one] { $n } acréscimo
       *[other] { $n } acréscimos
    }
copies_all_view-grows = O mod acrescenta as cópias novas a esta, por isso só dá para apagá-la junto com todas as cópias anteriores desse mod.
copies_all_view-sealed = O mod acrescenta as cópias novas a esta, e ao lado há uma cópia desse mod que o Modivi não sabe ler. Por isso esta não pode ser apagada.
copies_all_view-gone = Estes mundos não estão mais no jogo
copies_all_view-gone-text = As cópias são tudo o que restou deles.
# $size: "3,1 ГБ".
copies_all_view-rest = Outros { $size } nessas pastas não são cópias de mundos ou são cópias que o Modivi não sabe ler. Ele não mexe neles.

## The question before copies are deleted for good
copies_all_view-ask = Apagar para sempre { $n ->
        [one] { $n } cópia
       *[other] { $n } cópias
    } de mundos — { $size }?
copies_all_view-ask-one = Apagar para sempre a cópia do mundo “{ $world }” — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Apagar para sempre a última cópia do mundo “{ $world }”?
       *[other] Apagar para sempre todas as cópias do mundo “{ $world }”?
    }
copies_all_view-ask-text = { $n ->
        [1] O mundo em si não muda. Mas uma cópia apagada não volta: ela não vai estar em “{ history-title }”.
       *[other] Os mundos em si não mudam. Mas cópias apagadas não voltam: elas não vão estar em “{ history-title }”.
    }
copies_all_view-ask-only = Não há outras cópias deste mundo. Se algo acontecer com ele, não vai haver de onde trazê-lo de volta.
copies_all_view-ask-gone = Este mundo não está mais no jogo
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] A cópia de { $when } ({ $size }) é tudo o que restou dele. Se ela for apagada, não vai haver de onde trazer o mundo de volta.
       *[other] Estas cópias ({ $size }) são tudo o que restou dele. Se elas forem apagadas, não vai haver de onde trazer o mundo de volta.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] O mundo { $names } não está mais no jogo. Sem as cópias, não vai haver de onde trazê-lo de volta.
       *[other] Os mundos { $names } não estão mais no jogo. Sem as cópias, não vai haver de onde trazê-los de volta.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = A cópia do mundo “{ $world }” ({ $when }) foi feita antes da passagem para { $mc }. Sem ela dá para trazer de volta o jogo em si, mas não este mundo.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = O FTB Backups 3 vai continuar mostrando as cópias apagadas na lista dele no jogo, mas não vai dar para voltar a elas.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } cópia
       *[other] { $n } cópias
    }
copies_all_view-ask-newest = Fica a mais nova: { $days ->
        [0] hoje, { $time }.
        [1] ontem, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = A mais nova das que ficam: { $days ->
        [0] hoje, { $time }.
        [1] ontem, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Não vai sobrar nenhuma cópia deste mundo.
