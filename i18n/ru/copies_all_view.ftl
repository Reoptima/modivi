# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Показать копии
copies_all_view-hide = Свернуть
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Ещё { $size } занимают копии миров.
copies_all_view-about = Из копии можно вернуть мир, если с ним что-то случится. Отметь те, что больше не нужны.
copies_all_view-none = Копий миров пока нет. Сделать копию можно в окне мира, на вкладке «{ world-tab-copies }».
copies_all_view-extra = Выбрать все, кроме самых новых
copies_all_view-delete = Удалить выбранные
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } копия
        [few] { $n } копии
       *[many] { $n } копий
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Все копии мира «{ $world }»
copies_all_view-tick-copy = Копия мира «{ $world }»: { $when }
copies_all_view-folder-name = Показать файл копии мира «{ $world }»: { $when }
copies_all_view-back-name = Вернуть мир «{ $world }» из копии: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = игра
# Marks of a copy.
copies_all_view-newest = самая новая
copies_all_view-only = единственная
copies_all_view-before = до перехода на { $mc }
    .tip = Эту копию я сделал перед переходом игры на { $mc }. С ней переход можно отменить вместе с миром.
copies_all_view-broken = испорчена
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Полная и { $n } { $n ->
        [one] дополнение
        [few] дополнения
       *[many] дополнений
    } к ней
copies_all_view-grows = Мод дописывает к этой копии новые, поэтому удалить её можно только вместе со всеми прежними копиями этого мода.
copies_all_view-sealed = Мод дописывает к этой копии новые, а рядом лежит его копия, которую Modivi не умеет прочитать. Поэтому удалить эту нельзя.
copies_all_view-gone = Этих миров в игре уже нет
copies_all_view-gone-text = Копии — всё, что от них осталось.
# $size: "3,1 ГБ".
copies_all_view-rest = Ещё { $size } в этих папках — не копии миров или копии, которые Modivi не умеет прочитать. Их он не трогает.

## The question before copies are deleted for good
copies_all_view-ask = Удалить навсегда { $n ->
        [one] { $n } копию
        [few] { $n } копии
       *[many] { $n } копий
    } миров — { $size }?
copies_all_view-ask-one = Удалить навсегда копию мира «{ $world }» — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Удалить навсегда последнюю копию мира «{ $world }»?
       *[other] Удалить навсегда все копии мира «{ $world }»?
    }
copies_all_view-ask-text = { $n ->
        [1] Сам мир не изменится. А вот удалённую копию вернуть нельзя: в «{ history-title }» она не попадёт.
       *[other] Сами миры не изменятся. А вот удалённые копии вернуть нельзя: в «{ history-title }» они не попадут.
    }
copies_all_view-ask-only = Других копий этого мира нет. Если с ним что-то случится, вернуть его будет не из чего.
copies_all_view-ask-gone = Этого мира в игре уже нет
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] Копия от { $when } ({ $size }) — всё, что от него осталось. Удалишь её — и вернуть мир будет неоткуда.
       *[other] Эти копии ({ $size }) — всё, что от него осталось. Удалишь их — и вернуть мир будет неоткуда.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] Мира { $names } в игре уже нет. Без копий вернуть его будет неоткуда.
       *[other] Миров { $names } в игре уже нет. Без копий вернуть их будет неоткуда.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = Копия мира «{ $world }» ({ $when }) сделана до перехода на { $mc }. Без неё можно будет вернуть саму игру, но не этот мир.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 и дальше будет показывать удалённые копии в своём списке в игре, но вернуться к ним не получится.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } копия
        [few] { $n } копии
       *[many] { $n } копий
    }
copies_all_view-ask-newest = Останется самая новая: { $days ->
        [0] сегодня, { $time }.
        [1] вчера, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = Самая новая из оставшихся: { $days ->
        [0] сегодня, { $time }.
        [1] вчера, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Копий этого мира не останется.
