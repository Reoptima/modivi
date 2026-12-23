# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Показати копії
copies_all_view-hide = Згорнути
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Ще { $size } займають копії світів.
copies_all_view-about = З копії можна повернути світ, якщо з ним щось станеться. Познач ті, що більше не потрібні.
copies_all_view-none = Копій світів поки немає. Зробити копію можна у вікні світу, на вкладці «{ world-tab-copies }».
copies_all_view-extra = Вибрати всі, крім найновіших
copies_all_view-delete = Видалити вибрані
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } копія
        [few] { $n } копії
       *[many] { $n } копій
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = Усі копії світу «{ $world }»
copies_all_view-tick-copy = Копія світу «{ $world }»: { $when }
copies_all_view-folder-name = Показати файл копії світу «{ $world }»: { $when }
copies_all_view-back-name = Повернути світ «{ $world }» із копії: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = гра
# Marks of a copy.
copies_all_view-newest = найновіша
copies_all_view-only = єдина
copies_all_view-before = до переходу на { $mc }
    .tip = Цю копію я зробив перед переходом гри на { $mc }. З нею перехід можна скасувати разом зі світом.
copies_all_view-broken = пошкоджена
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Повна і { $n } { $n ->
        [one] доповнення
        [few] доповнення
       *[many] доповнень
    } до неї
copies_all_view-grows = Мод дописує до цієї копії нові, тому видалити її можна лише разом з усіма попередніми копіями цього мода.
copies_all_view-sealed = Мод дописує до цієї копії нові, а поруч лежить його копія, яку Modivi не вміє прочитати. Тому видалити цю не можна.
copies_all_view-gone = Цих світів у грі вже немає
copies_all_view-gone-text = Копії — усе, що від них залишилося.
# $size: "3,1 ГБ".
copies_all_view-rest = Ще { $size } у цих теках — не копії світів або копії, які Modivi не вміє прочитати. Їх він не чіпає.

## The question before copies are deleted for good
copies_all_view-ask = Видалити назавжди { $n ->
        [one] { $n } копію
        [few] { $n } копії
       *[many] { $n } копій
    } світів — { $size }?
copies_all_view-ask-one = Видалити назавжди копію світу «{ $world }» — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] Видалити назавжди останню копію світу «{ $world }»?
       *[other] Видалити назавжди всі копії світу «{ $world }»?
    }
copies_all_view-ask-text = { $n ->
        [1] Сам світ не зміниться. А от видалену копію повернути не можна: у «{ history-title }» її не буде.
       *[other] Самі світи не зміняться. А от видалені копії повернути не можна: у «{ history-title }» їх не буде.
    }
copies_all_view-ask-only = Інших копій цього світу немає. Якщо з ним щось станеться, повернути його буде ні з чого.
copies_all_view-ask-gone = Цього світу в грі вже немає
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] Копія від { $when } ({ $size }) — усе, що від нього залишилося. Видалиш її — і повернути світ буде ні з чого.
       *[other] Ці копії ({ $size }) — усе, що від нього залишилося. Видалиш їх — і повернути світ буде ні з чого.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] Світу { $names } у грі вже немає. Без копій повернути його буде ні з чого.
       *[other] Світів { $names } у грі вже немає. Без копій повернути їх буде ні з чого.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = Копію світу «{ $world }» ({ $when }) зроблено до переходу на { $mc }. Без неї можна буде повернути саму гру, але не цей світ.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 і далі показуватиме видалені копії у своєму списку в грі, але повернутися до них не вийде.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } копія
        [few] { $n } копії
       *[many] { $n } копій
    }
copies_all_view-ask-newest = Залишиться найновіша: { $days ->
        [0] сьогодні, { $time }.
        [1] учора, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = Найновіша з тих, що залишаться: { $days ->
        [0] сьогодні, { $time }.
        [1] учора, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Копій цього світу не залишиться.
