# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Поиск
    .tip = Найти что угодно: страницу, мод или его настройку ({ $keys })
search-hint = Что найти? Страницу, мод или настройку
search-start = Например: «тормозит», «Sodium», «туман» или «отменить».
search-nothing = Ничего не нашлось. Попробуй другое слово — или поищи на Modrinth.
# Under «Например…» while nothing is typed.
search-at-tip = Знак @ и имя мода — искать только в нём.
# `@` keeps to a mod that is not installed; $name: the word typed.
search-no-mod = Мода «{ $name }» нет среди установленных.
search-mod-nothing = В этом моде ничего не нашлось. Попробуй другое слово.
search-reading = Смотрю настройки модов…
search-layout = Похоже, была включена другая раскладка. Ищу «{ $query }».
search-group-places = Страницы и действия
search-group-items = Установлено
search-more = Ещё { $n } — показать
search-modrinth = Найти на Modrinth: «{ $query }»
    .sub = Новые моды для твоей игры
search-keys-pick = выбрать
search-keys-open = открыть
search-keys-close = закрыть
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Ресурспак
    [shader] Шейдер
    [datapack] Датапак
    [plugin] Плагин
    [library] Библиотека
   *[mod] Мод
}
search-off = выключен
search-on-value = вкл.
search-off-value = выкл.

## Where each place is in the window: under its name

search-spot-menu = Меню
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Моя игра: можно ли играть
    .words = главная начало проверка проблемы ошибки исправить всё готово миры
search-go-mods = Мои моды
    .words = сборка список установленные включить выключить убрать удалить библиотеки помощники
search-go-updates = Обновления
    .words = обновить всё новые версии свежие устарели { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Выключенные моды
    .words = отключённые выключил не работают
search-go-packs = { pages-tab-packs }
    .words = ресурс паки текстуры текстурпаки картинки звуки
search-go-shaders = { pages-tab-shaders }
    .words = тени свет графика красиво Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = дата паки миры
search-go-catalog = { main-nav-catalog }
    .words = новые моды каталог скачать установить добавить новое Modrinth ресурспаки шейдеры
search-go-crashes = { main-nav-crashes }
    .words = вылетает крашится краш падает не запускается закрывается ошибка сломалось
search-go-more = { main-nav-more }
    .words = другое остальное меню
search-go-upgrade = { pages-tab-upgrade }
    .words = перейти обновить игру версия Minecraft майнкрафт
search-go-speed = { speed-title }
    .words = тормоза лагает лаги фпс медленно ускорить оптимизация дальность прорисовки Sodium Lithium память ОЗУ RAM
search-go-keys = { keys-title }
    .words = управление кнопки конфликт одна клавиша два действия переназначить сочетания
search-go-server = { more-server }
    .words = сервер пустит ли меня зайти подключиться мультиплеер сетевая игра моды сервера
search-go-own-server = { own_server-title }
    .words = свой сервер мой сервер папка сервера server.properties eula моды сервера синхронизировать синхронизация Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = отдать другу сохранить файл сборки mrpack картинка Wi-Fi вайфай список модов
search-go-take = Взять чужую сборку модов
    .words = получить принять открыть файл сборки mrpack картинка Wi-Fi вайфай у друга
search-go-world = { world_share-title }
    .words = отдать мир поделиться миром сохранить мир карта другу
search-go-history = { history-title }
    .words = история изменений отменить вернуть назад откат копия бэкап что менялось
search-go-cleaning = { space-title }
    .words = место на диске очистить удалить старое бэкапы логи отчёты кэш
search-go-access = { access-title }
    .words = доступность крупный текст шрифт мелко плохо видно контраст контрастный режим диктор экранный чтец программа экранного доступа NVDA анимация движение уведомления сообщения
search-go-settings = Настройки Modivi
    .words = настройки программы параметры бета версии
search-go-memory = { setup-memory-title }
    .words = оперативная память ОЗУ RAM гигабайты не хватает памяти выделить
search-go-language = Язык окна
    .words = язык перевод русский английский language
search-go-update = Версия и обновления Modivi
    .words = обновить Modivi программу проверить обновления версия номер версии какая версия бета новая
search-go-playful = { setup-playful }
    .words = анимации анимация движение весело живые пружинят искорки галочки выключить анимации
search-go-festive = { setup-festive }
    .words = праздник новый год зима снег рождество праздничное убрать снег выключить снег
search-go-card = { setup-card-title }
    .words = видеокарта графика nvidia geforce rtx intel amd radeon 3d плавнее батарея
search-go-parts = { setup-parts }
    .words = загрузка скачивание медленно долго замирает зависает застряла обрывается не качается по частям
search-go-folder = { more-folder }
    .words = открыть папку .minecraft майнкрафт проводник файлы
search-go-tune = { settings-all-title }
    .words = конфиги config параметры модов настройки шейдеров
search-go-tour = { setup-tour-title }
    .words = помощь как пользоваться подсказки где что
search-go-play = Играть
    .words = запустить игру старт лаунчер начать
search-go-check = Проверить снова
    .words = проверить заново обновить проверку моды
search-go-quiz = { quiz-title }
    .words = анкета подбор подобрать что поставить начать играть с модами стартовый набор Fabric NeoForge загрузчик моды для друзей шейдеры карта
search-go-tips = { tour-tips }
    .words = советы подсказки обучение группы ещё мир карта
search-go-news = { tour-news }
    .words = что нового статья возможности снимки версия о программе
search-go-support = { support-title }
    .words = поддержать помочь звёздочка звезда github гитхаб ссылка рассказать донат ko-fi kofi patreon патреон предложить идею отзыв
search-go-game = Выбрать игру
    .words = версия игры установка лаунчер Prism Modrinth App CurseForge ATLauncher
search-go-ai = { mcp-title }
    .words = нейросеть ии искусственный интеллект клод чатгпт claude chatgpt codex mcp коннектор подключить
search-go-wait = { setup-wait-title }
    .words = ждать подождать ожидание секунды таймер отсчёт удалить сразу кнопка не ждать
