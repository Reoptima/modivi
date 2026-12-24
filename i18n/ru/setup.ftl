# Texts of src/screens/setup.rs: «Настройки» of Modivi, a page: the language, the theme, which updates to offer,
# the check before them, the game's memory, the tour. The text's size is in «Специальные возможности».

setup-lang-title = Язык
# The choice "as the game says". $name: the language, named in itself ("Русский", "English").
setup-lang-game = Как в игре: { $name }
# The choice "as the computer says" (Windows, or Linux/macOS).
setup-lang-system = Как на компьютере: { $name }
# Neither the game nor the computer speaks one of ours.
setup-lang-default = Как обычно: { $name }
setup-lang-hint = Слова в окне программы. Названия и описания модов остаются как у авторов.
setup-look-title = Вид
setup-theme-system = { common-as-system }
setup-theme-light = Светлая
setup-theme-dark = Тёмная
# A switch under the theme: the playful touches of the window; its line says what they are.
setup-playful = Игривые анимации
    .text = Переключатели пружинят, подсветка вкладок тянется за щелчком, галочки рисуются сами, числа подпрыгивают, ожидание — квадратик, как при создании мира, а когда всё исправлено — искорки. Окна и списки всё равно плавно появляются: так видно, что поменялось.
# Under it while all motion is stilled: by «Меньше движения» in Modivi, or by the system.
setup-playful-calm = Сейчас их не видно: в разделе «{ access-title }» включено «{ access-calm }».
setup-playful-system = Сейчас их не видно: в системе выключены эффекты анимации.
# A switch under the playful animations: the winter look.
setup-festive = Праздничный вид
    .text = С 15 декабря по 14 января на слове Modivi в меню лежит снег. В контрастном режиме его нет.
setup-look-hint = «Как в системе» — светлая или тёмная, как выбрано в настройках компьютера.
# The line under the look in the settings: it opens «Специальные возможности».
setup-access = Контрастный режим, размер текста и меньше движения — в разделе «{ access-title }».
    .open = Открыть
setup-card-title = Видеокарта
setup-card-hint = Какая видеокарта рисует окно Modivi. С быстрой 3D-карта мира идёт плавнее, но Modivi занимает больше памяти, компьютер больше шумит и быстрее садится батарея. На саму игру это не влияет.
setup-card-system = Как решит Windows
setup-card-light = Экономная: { $name }
setup-card-fast = Быстрая: { $name }
setup-card-now = Сейчас рисует { $name }.
setup-card-later = Заработает, когда Modivi откроется снова.
setup-card-reopen = Открыть снова
    .busy = { update-restart.busy }
setup-card-windows = Выбрать видеокарту для Modivi можно в настройках графики Windows.
    .open = { pages-tip-graphics }
setup-title = Настройки
setup-about = Язык, память для игры и какие обновления предлагать.
setup-channel-title = Какие обновления предлагать
setup-channel-release = Только стабильные (лучший выбор)
    .tip = Версии, которые авторы считают готовыми
setup-channel-beta = Стабильные и бета-версии
    .tip = Беты почти готовы, но в них бывают ошибки
setup-channel-alpha = Все, даже альфа-версии
    .tip = Самые свежие и самые сырые
setup-channel-hint = Уже стоящие версии это не меняет — только то, что будет предлагаться к обновлению.
setup-precheck-title = Перед тем как обновить или поставить
setup-precheck = Проверять, не сломается ли что-нибудь
setup-precheck-hint = Прочитаю из новых версий и из модов, которые ставишь, какие моды и версии им нужны, и заранее скажу, если что-то перестанет работать. Для этого скачиваю только часть каждого файла: обычно от 100 КБ до 1 МБ, у самых больших модов — несколько мегабайт. Если интернет с лимитом, галочку можно снять.
setup-precheck-big = Проверять заранее и большие сборки
    .hint = Заранее узнаю, сколько модов можно обновить. Обычно читаю на это до 15 МБ, и только когда вышло что-то новое. Больше 50 МБ за раз не читаю: в большой сборке число появится после кнопки «{ pages-ups-new.button }». С галочкой прочитаю всё сразу.
# A section under «Перед тем как обновить или поставить», with the «Бета» pill (common-beta). On unless turned off: it switches
# itself on where downloads stall, and off when the network is all right again. -on/-off: whether it is on now.
setup-parts-title = Загрузка
setup-parts = Загрузка по частям
setup-parts-hint = Если загрузка замирает или идёт очень медленно, Modivi сам качает файлы маленькими частями, по нескольку сразу, и проверяет их как обычно. Когда сеть снова в порядке, всё идёт как обычно.
setup-parts-on = Сейчас включена.
setup-parts-off = Сейчас не нужна.
# The same name in Ctrl+K.
setup-memory-title = Память для игры
setup-memory-none = В лаунчере нет установки с этой версией игры, поэтому память здесь не поменять.
# Instead of the memory choice, for a game of another launcher. $launcher: Prism Launcher or Modrinth App (names).
setup-memory-other = Память для этой установки ставят в { $launcher }, в её настройках.
# $now: how much the game may take now, with its unit ("4 ГБ").
setup-memory-now = Сейчас игре можно брать до { $now }.
# The same, and how much memory the computer has. $pc: gigabytes.
setup-memory-now-pc = Сейчас игре можно брать до { $now }. В компьютере — { $pc } ГБ.
setup-memory-too-much = Это больше половины памяти компьютера. Если начнёт тормозить и игра, и всё остальное, — поставь поменьше.
# A choice of memory, in gigabytes.
setup-memory-gb = { $gb } ГБ
# The button that sets it. $gb: gigabytes.
setup-memory-set = Поставить { $gb } ГБ
    .tip = Поменяю только память в твоей установке в лаунчере — вернуть можно в окне «{ history-title }»
# The same button when that much is set already.
setup-memory-is = Уже стоит { $gb } ГБ
setup-memory-hint = Обычно хватает 4–6 ГБ, для больших сборок и шейдеров — 6–8. Больше половины [оперативной памяти](term-ram) компьютера не предлагаю: ему самому нужна память.
# The same name in Ctrl+K.
setup-tour-title = Обучение
setup-tour-again = Показать обучение ещё раз
    .tip = Короткая прогулка по окну: что тут где

## Waiting before deleting: a tick for each kind (ticked: its question's button opens after a few seconds)
setup-wait-title = Подождать перед удалением
setup-wait-hint = Перед удалением всегда есть вопрос. Его кнопка нажимается не сразу, а через несколько секунд — чтобы успеть прочитать, что удалится. Сними галочку, и кнопка будет нажиматься сразу. Вопрос останется.
# Under each kind: what goes, and whether it can be put back.
setup-wait-copies = Копии в «{ history-title }»
    .text = Удаляются навсегда: вернуть эти изменения будет уже нельзя.
setup-wait-space = { space-title }
    .text = Навсегда удаляется отмеченное в «{ space-free-title }»: кэши модов, старые журналы игры и отчёты о вылетах, старые копии.
setup-wait-worlds = { space-what-world-backups }
    .text = Удаляются навсегда. Вернуть мир из удалённой копии будет уже нельзя.
setup-wait-trim = { world_trim-title }
    .text = Убранные части мира лягут в резервную копию: обрезку можно отменить в окне «{ history-title }».
# For a screen reader: a tick with its section. $card: the section's title; $what: the tick's words.
setup-wait-name = { $card }: { $what }

## Waiting before a hint the game does not give (`world/hint.rs`): one tick, as for deleting
setup-hint-wait-title = Подождать перед подсказкой
setup-hint-wait-hint = Перед подсказкой, которой нет в игре, всегда есть вопрос. Его кнопка нажимается не сразу, а через несколько секунд — чтобы успеть прочитать, что она покажет. Сними галочку, и кнопка будет нажиматься сразу. Вопрос останется.
setup-hint-wait = Подсказки, которых нет в игре
    .text = Поиск блока по всему миру и то, что лежит в неоткрытых хранилищах.
