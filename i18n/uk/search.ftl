# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Пошук
    .tip = Знайти що завгодно: сторінку, мод або його налаштування ({ $keys })
search-hint = Що знайти? Сторінку, мод або налаштування
search-start = Наприклад: «гальмує», «Sodium», «туман» або «скасувати».
search-nothing = Нічого не знайшлося. Спробуй інше слово — або пошукай на Modrinth.
search-reading = Дивлюся налаштування модів…
search-layout = Схоже, була ввімкнена інша розкладка. Шукаю «{ $query }».
search-group-places = Сторінки й дії
search-group-items = Встановлено
search-more = Ще { $n } — показати
search-modrinth = Знайти на Modrinth: «{ $query }»
    .sub = Нові моди для твоєї гри
search-keys-pick = вибрати
search-keys-open = відкрити
search-keys-close = закрити
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Пакет ресурсів
    [shader] Шейдер
    [datapack] Пакет даних
    [plugin] Плагін
    [library] Бібліотека
   *[mod] Мод
}
search-off = вимкнений
search-on-value = увімк.
search-off-value = вимк.

## Where each place is in the window: under its name

search-spot-menu = Меню
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = Моя гра: чи можна грати
    .words = головна початок перевірка проблеми помилки виправити все готово світи чи можна грати
search-go-mods = Мої моди
    .words = збірка список встановлені увімкнути вимкнути прибрати видалити бібліотеки помічники
search-go-updates = Оновлення
    .words = оновити все нові версії застарілі { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Вимкнені моди
    .words = відключені вимкнув не працюють
search-go-packs = { pages-tab-packs }
    .words = ресурспаки текстури текстурпаки картинки звуки
search-go-shaders = { pages-tab-shaders }
    .words = тіні світло графіка гарно Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = датапаки світи
search-go-catalog = { main-nav-catalog }
    .words = нові моди каталог завантажити встановити додати Modrinth пакети ресурсів шейдери
search-go-crashes = { main-nav-crashes }
    .words = вилітає крашиться краш падає не запускається закривається помилка зламалося
search-go-more = { main-nav-more }
    .words = інше решта меню
search-go-upgrade = { pages-tab-upgrade }
    .words = перейти оновити гру версія Minecraft майнкрафт
search-go-speed = { speed-title }
    .words = гальма гальмує лагає лаги фпс повільно прискорити оптимізація дальність промальовування Sodium Lithium пам’ять ОЗП RAM
search-go-keys = { keys-title }
    .words = керування кнопки конфлікт одна клавіша дві дії перепризначити сполучення
search-go-server = { more-server }
    .words = сервер чи пустить мене зайти підключитися мультиплеєр мережева гра моди сервера
search-go-own-server = { own_server-title }
    .words = свій сервер мій сервер тека сервера server.properties eula моди сервера синхронізувати синхронізація Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = віддати другу зберегти файл збірки mrpack картинка Wi-Fi вайфай список модів
search-go-take = Взяти чужу збірку модів
    .words = отримати прийняти відкрити файл збірки mrpack картинка Wi-Fi вайфай друг
search-go-world = { world_share-title }
    .words = віддати світ поділитися світом зберегти світ мапа карта другу
search-go-history = { history-title }
    .words = історія змін скасувати повернути назад відкат копія бекап що змінювалося
search-go-cleaning = { space-title }
    .words = місце на диску очистити видалити старе бекапи логи звіти кеш
search-go-access = { access-title }
    .words = доступність спеціальні можливості великий текст шрифт дрібно погано видно контраст контрастний режим диктор екранний читач читач екрана програма екранного доступу NVDA анімація рух сповіщення повідомлення
search-go-settings = Налаштування Modivi
    .words = налаштування програми параметри бета версії
search-go-memory = { setup-memory-title }
    .words = оперативна пам’ять ОЗП RAM гігабайти не вистачає пам’яті виділити
search-go-language = Мова вікна
    .words = мова переклад українська англійська language
search-go-update = Версія та оновлення Modivi
    .words = оновити Modivi програму перевірити оновлення версія номер версії яка версія бета нова
search-go-playful = { setup-playful }
    .words = анімації анімація рух весело живі пружинять іскорки галочки вимкнути анімації
search-go-festive = { setup-festive }
    .words = свято новий рік зима сніг різдво святкове прибрати сніг вимкнути сніг
search-go-card = { setup-card-title }
    .words = відеокарта графіка nvidia geforce rtx intel amd radeon 3d плавніше батарея
search-go-parts = { setup-parts }
    .words = завантаження завантажити повільно завмирає зависає обривається не завантажується частинами
search-go-folder = { more-folder }
    .words = відкрити теку папка .minecraft майнкрафт провідник файли
search-go-tune = { settings-all-title }
    .words = конфіги config параметри модів налаштування шейдерів
search-go-tour = { setup-tour-title }
    .words = допомога як користуватися підказки де що
search-go-play = Грати
    .words = запустити гру старт лаунчер почати
search-go-check = Перевірити знову
    .words = перевірити заново оновити перевірку моди
search-go-quiz = { quiz-title }
    .words = анкета підбір підібрати що поставити почати грати з модами стартовий набір Fabric NeoForge завантажувач моди для друзів шейдери мапа
search-go-tips = { tour-tips }
    .words = поради підказки навчання групи ще світ мапа
search-go-news = { tour-news }
    .words = що нового стаття можливості знімки версія про програму
search-go-support = { support-title }
    .words = підтримати допомогти зірочка зірка github гітхаб посилання розповісти донат ko-fi kofi patreon патреон запропонувати ідею відгук
search-go-game = Вибрати гру
    .words = версія гри інсталяція лаунчер Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = нейромережа ші штучний інтелект claude chatgpt codex mcp під’єднати
search-go-wait = { setup-wait-title }
    .words = чекати почекати очікування секунди таймер відлік видалити одразу кнопка не чекати

search-at-tip = Знак @ та назва мода — шукати лише в ньому.
search-no-mod = Мода «{ $name }» немає серед установлених.
search-mod-nothing = У цьому моді нічого не знайшлося. Спробуй інше слово.
