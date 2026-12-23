# Тексти src/launcher/quiz.rs і quiz_view.rs. Примітки — у російському файлі.

quiz-title = Підібрати моди
quiz-about = Кілька запитань — і Modivi підбере моди під те, як ти граєш. Ставить тільки те, чого ще немає.
quiz-step = Крок { $n } з 2: { $name }
quiz-step-loader = Завантажувач
quiz-step-wishes = Що потрібно в грі
quiz-next = Далі

quiz-loader-question = Який завантажувач модів поставити?
quiz-loader-about = Завантажувач запускає моди. Кожен мод зроблений під свій завантажувач, тож від вибору залежить, які моди можна поставити.
quiz-mod-first = Щоб поставити «{ $name }», грі потрібен завантажувач модів, а його поки немає. Постав завантажувач тут, а потім повернися по мод у «{ main-nav-catalog }».
quiz-recommended = Радимо
quiz-count = Модів для Minecraft { $mc } на Modrinth: { $count }.
quiz-count-most = Найбільше модів для Minecraft { $mc } на Modrinth: { $count }.
quiz-site = Сайт { $site }
quiz-fabric-first = До нових версій гри зазвичай виходить першим: у день їхнього виходу або раніше.
quiz-fabric-modivi = Modivi ставить його сам, разом із Fabric API, і так само прибирає — одним записом у «{ history-title }».
quiz-fabric-guide = Як ставити і де шукати моди
quiz-neoforge-old = Найбільше модів для NeoForge — на Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Для нього і для Forge зроблено багато великих модів про техніку й магію — Create, Mekanism, Applied Energistics 2. До нових версій гри вони зазвичай виходять пізніше.
quiz-neoforge-how = Ставиться власним встановлювачем із сайту NeoForge. Коли він стане, Modivi помітить його і повернеться до цих запитань.
quiz-quilt = Відгалуження Fabric: запускає більшість модів для Fabric, а моди беруть у нього Fabric API. Завантажувач у беті з 2022 року; свою бібліотеку QSL Quilt закрив у грудні 2025-го. Modivi ставить його сам.
quiz-forge = Завантажувач, від якого у 2023 році відокремився NeoForge. Потрібен здебільшого для старих збірок. Ставиться власним встановлювачем із сайту.
quiz-forge-old = Найбільше модів у Forge — для Minecraft 1.20.1: { $count }.
quiz-more-loaders = Ще два завантажувачі: Quilt і Forge
quiz-no-numbers = Скільки модів у кожного, зараз не дізнатися: Modrinth не відповів.
quiz-loader-bar = Завантажувач: { $loader }

quiz-with = Гратимеш з іншими?
    .hint = Якщо тільки в «Грі наодинці», нічого не познач.
quiz-host = Мій світ для друзів
    .text = У грі це кнопка «Відкрити для LAN»: друзі заходять через Wi-Fi поруч або через інтернет.
quiz-server = На сервері
    .text = Сервер із «Гри в мережі». Частина модів працює там, тільки якщо стоїть і на сервері.
quiz-what = Що додати?
    .hint = Можна вибрати кілька.
quiz-faster = Швидше
    .text = Більше кадрів, гра плавніша.
quiz-prettier = Гарніше
    .text = Шейдери: світло, тіні, вода і небо.
quiz-handier = Зручніше
    .text = Мапа, рецепти, підказки, інвентар.
quiz-new = Нове в грі
    .text = Моби, блоки, пригоди. Світи почнуть залежати від цих модів.

quiz-list = Що поставлю
quiz-group = { $wish }: { $n } з { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } з { $all }
quiz-group-none = { $wish }: нічого не поставлю
quiz-looking = Дивлюся, що вийшло для Minecraft { $mc }…
quiz-looking-new = Дивлюся, яка версія гри підійде і що для неї вийшло…
quiz-other-game = { $loader } з Fabric API для Minecraft { $shown } немає, тому поставлю його для Minecraft { $mc }.
quiz-failed = Не вдалося запитати Modrinth: { $error }
quiz-is-off = Уже є, але вимкнений — увімкну
quiz-taken = Уже є: { $name }
quiz-refused = Не уживається з «{ $name }»
quiz-not-out = Для { $mc } поки немає
quiz-unasked = Не вдалося дізнатися в Modrinth
quiz-needs-shaders = Потрібен Iris: без нього шейдер не покажеться
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = Що таке «{ $name }»: опис і картинки
quiz-none-out = Для { $loader } { $mc } моди з цього набору поки не вийшли.
quiz-speed-page = Що ще можна зробити — «{ speed-title }»
quiz-already = Уже є: { $names }
quiz-who-host = тільки в тебе
    .tip = Друзям ставити не треба: вони заходять без цього мода.
quiz-who-all = потрібен у всіх
    .tip = Працює, тільки коли стоїть у всіх, хто грає разом, і на сервері.
quiz-server-about = Моди для швидкості, мапи й рецептів пустить будь-який сервер. Моди з новими блоками потрібні ті самі, що стоять на сервері, — це покаже перевірка сервера.
quiz-new-about = Таких модів тисячі, і вибирати їх краще самому. У «{ main-nav-catalog }» є розділи «{ ui-category-adventure }», «{ ui-category-mobs }», «{ ui-category-worldgen }» і «{ ui-category-decoration }».
quiz-new-find = Відкрити «{ main-nav-catalog }»
quiz-api = І Fabric API — основа, вона потрібна майже всім модам для Fabric.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Основа
quiz-api-row = Вона потрібна майже всім модам для Fabric: без неї багато з них не запуститься.
quiz-nothing-asked = Познач, що потрібно в грі.

quiz-mod-iris = Показує шейдери і працює разом із Sodium.
quiz-mod-oculus = Показує шейдери в грі з Forge.
quiz-mod-complementary = Шейдер: м’яке світло, тіні, вода і хмари. Увімкнеться одразу; вимкнути його можна у списку «{ pages-tab-shaders }».
quiz-mod-lights = Смолоскип у руці світить довкола, а не тільки поставлений.
quiz-mod-minimap = Маленька мапа в куті екрана.
quiz-mod-worldmap = Велика мапа всього, що ти вже дослідив.
quiz-mod-jei = Рецепти всіх предметів: що з чого крафтиться.
quiz-mod-jade = Підказка вгорі екрана: що за блок чи істота перед тобою.
quiz-mod-appleskin = Показує, наскільки їжа насичує.
quiz-mod-mousetweaks = Швидше перекладати предмети мишею і коліщатком.
quiz-mod-zoomify = Наближення, як у підзорній трубі, на одній клавіші.
quiz-mod-e4mc = Дає адресу твого світу: за нею друзі заходять через інтернет, без налаштування роутера. З’єднання йде через сервери автора мода.
quiz-mod-voice = Голос із тими, хто грає у твоєму світі. Працює у світі, відкритому для LAN через Wi-Fi поруч; через e4mc голос не йде. Сам не позначений: познач, якщо хочеш говорити голосом.
quiz-server-jei = На сервері рецепти видно, тільки якщо JEI стоїть і там.
quiz-server-minimap = Деякі сервери не дозволяють показувати на мапі інших гравців і мобів.

quiz-bar-first = Спершу постав { $loader }
quiz-by-hand = Завантаж встановлювач із сайту { $loader }, відкрий його, вибери { common-install-client } і підтверди. Встановлювач — це файл .jar; якщо він не відкривається, на комп’ютері немає Java, і тоді простіше вибрати Fabric. Коли завантажувач стане, Modivi помітить його і відкриє цей список.
quiz-pick-fabric = Вибрати Fabric

quiz-bar = { $n ->
        [one] { $n } мод
        [few] { $n } моди
       *[many] { $n } модів
    } для { $loader } і Minecraft { $mc }
quiz-install = Поставити { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }
    .tip = Усе стане одним записом у «{ history-title }» — і так само повернеться.
quiz-bar-none = Усе позначене вже є
quiz-see-list = Переглянути список

quiz-after = Коли моди стануть
    .catalog = Знайти ще моди
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = Моди з цих наборів не додають нових блоків і предметів, тож світи від них не залежать: будь-який можна потім вимкнути. А якщо щось не сподобається, усе повернеться у вікні «{ history-title }».
quiz-ask-check = Якщо поставити ці моди, гра може не запуститися

quiz-other-no-loader = У цій інсталяції немає завантажувача модів. Його ставить { $launcher }: у налаштуваннях цієї інсталяції або в новій інсталяції з Fabric. Коли завантажувач там з’явиться, повернися сюди — Modivi підбере моди.
quiz-has-loader = Завантажувач: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = Завантажувач змінює { $launcher }, у налаштуваннях інсталяції.

quiz-offer = Підібрати ще моди?
    .text = Кілька запитань — і Modivi запропонує моди для швидкості, краси, зручності й гри з друзями. Поставить тільки те, чого ще немає.
    .later = Не зараз
    .never = Більше не питати

quiz-ask-new = Почати грати з модами?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Поставити { $n } { $n ->
        [one] мод
        [few] моди
       *[many] модів
    }?
quiz-ok = Встановити
quiz-ask-what = Modivi встановить { $loader } { $version } для Minecraft { $mc } і додасть у лаунчер інсталяцію «{ $name }». Лаунчер сам її вибере.
quiz-ask-download = Саму гру { $mc } лаунчер завантажить, коли ти натиснеш у ньому «{ starter-play }», тому перший запуск буде довшим, ніж зазвичай.
quiz-ask-close = Закрий лаунчер Minecraft перед цим: відкритий лаунчер не побачить нову інсталяцію.
quiz-ask-open = Лаунчер Minecraft зараз відкритий. Закрий його, а потім натисни «{ quiz-ok }».
quiz-mod-menu = У меню гри з’явиться кнопка «Моди» з усіма модами та їхніми налаштуваннями.
