common-quote = «{ $text }»

common-list-sep = {", "}

common-close = Закрити

common-cancel = Скасувати

common-back = Назад

common-stop = Зупинити
common-pause = Пауза

common-beta = Бета
    .text = Розділ новий: він працює, але ще змінюється, і в ньому можуть бути помилки.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Порядок
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Докладніше

common-memory-unknown = Не вдалося дізнатися, скільки пам’яті в комп’ютері.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] «Установити клієнт» («Install client»)
       *[other] «Install client»
    }
common-install-server = { $loader ->
        [NeoForge] «Установити сервер» («Install server»)
       *[other] «Install server»
    }

common-group-off = Є в тебе, але вимкнені — увімкнути

common-close-game-first = Спершу закрий гру: вона сама переписує свої налаштування, коли закривається.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Як на комп’ютері
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = з { $from } до { $to }

common-bulk-all = Вибрати всі

common-bulk-picked = Вибрано: { $n }

common-bulk-clear = Зняти вибір

# Undo or delete a backup that is no longer there.
common-backup-missing = Копія недоступна. Можливо, її вже видалили або зміни вже скасовано.

# Gallery and mod screenshots.
common-picture = Зображення { $n } з { $total }

# Shared action on two pages.
common-delete-forever = Видалити назавжди

# Shared action on two pages.
common-check-again = Перевірити знову
