# Texts of src/catalog.rs: «Найти новое»: Modrinth's catalog of mods, resource packs, data packs and shaders.

## Sort orders of the catalog (Modrinth's search)
catalog-relevance = Подходящие
catalog-downloads = Популярные
catalog-newest = Новые
catalog-updated = Недавно обновлённые

## Finding new mods (Modrinth's catalog)
# $game: the game, as "Minecraft 1.21.4, Fabric".
catalog-about = Только то, что подходит к твоей игре ({ $game }). Всё, что нужно для мода, поставится вместе с ним.
# Under the page's line: for one who does not know what to look for. .link opens «Подобрать моды».
catalog-quiz = Не знаешь, что искать?
    .link = { quiz-title }
# $loader: Fabric, Quilt, NeoForge or Forge.
catalog-datapacks-about = Здесь [датапаки](term-datapack), у которых есть версия-мод для { $loader }. Такой датапак ставится в папку модов и работает сразу во всех мирах.
catalog-hint = Что ищем? Лучше по-английски: map, furniture…
# $error: why it failed.
catalog-error = Не получилось: { $error }
catalog-nothing = Ничего не нашлось. Попробуй другое слово — лучше по-английски.
catalog-nothing-filters = Ничего не нашлось. Попробуй убрать часть фильтров или поискать другое слово.
# Installs a mod, pack or shader (in the catalog and on a mod's page).
catalog-install = Поставить
catalog-have = Уже стоит
catalog-more = Показать ещё
# $count: how many, already in words ("14 тыс.").
catalog-found = Нашлось: { $count }
catalog-found-new = Нашлось нового: { $count }
catalog-hide = Скрыть установленное
    .tip = Не показывать то, что уже стоит в этой игре, даже выключенное. Узнаю по проекту на Modrinth, а не по имени файла.
# The button that shows the filters in a narrow window; $n: how many are chosen.
catalog-filters = Фильтры
catalog-filters-n = Фильтры: { $n }
catalog-reset = Сбросить фильтры
# Over the game version and the loader: they are not chosen, they come from the game.
catalog-game = Для этой игры
    .tip = Подставлено само: показываю только то, что подходит к этой версии игры и загрузчику.

## Where a mod runs
catalog-side = Где работает
catalog-side-any = Любые
catalog-side-client = В игре
    .tip = Моды, которые работают у тебя в игре. С ними можно заходить на любой сервер.
catalog-side-server = На сервере
    .tip = Моды для сервера. Игрокам ставить их не нужно.

## Groups of Modrinth's categories
catalog-head-categories = Категории
catalog-head-features = Что меняет
catalog-head-resolutions = Разрешение
    .tip = 16x — как в обычной игре. Чем больше число, тем чётче картинки и тяжелее для компьютера.
catalog-head-performance = Нагрузка на компьютер
    .tip = Насколько шейдер тяжёлый. Для слабого компьютера бери «низкую».
catalog-tags-waiting = Загружаю категории…
catalog-tags-failed = Категории не загрузились.
catalog-tags-again = Ещё раз

## Categories of resource packs and shaders (the mods' ones are in ui.ftl)
catalog-tag-combat = Сражения
catalog-tag-modded = Для модов
catalog-tag-realistic = Реалистичные
catalog-tag-simplistic = Простые
catalog-tag-themed = Тематические
catalog-tag-tweaks = Мелкие улучшения
catalog-tag-vanilla-like = Как в обычной игре
catalog-tag-audio = Звуки
catalog-tag-blocks = Блоки
catalog-tag-core-shaders = Шейдеры в ресурспаке
catalog-tag-entities = Существа
catalog-tag-environment = Природа и небо
catalog-tag-fonts = Шрифты
catalog-tag-gui = Интерфейс
catalog-tag-items = Предметы
catalog-tag-locale = Переводы
catalog-tag-models = Модели
# Resolutions "8x-" and "512x+".
catalog-tag-small = 8x и меньше
catalog-tag-big = 512x и больше
catalog-tag-cartoon = Мультяшные
catalog-tag-fantasy = Сказочные
catalog-tag-semi-realistic = Почти реалистичные
catalog-tag-atmosphere = Атмосфера
catalog-tag-bloom = Свечение
catalog-tag-colored-lighting = Цветной свет
catalog-tag-foliage = Листва
catalog-tag-path-tracing = Трассировка лучей
catalog-tag-pbr = Объёмные текстуры (PBR)
catalog-tag-reflections = Отражения
catalog-tag-shadows = Тени
# How heavy a shader is for the computer.
catalog-tag-potato = Очень слабый компьютер
catalog-tag-low = Низкая
catalog-tag-medium = Средняя
catalog-tag-high = Высокая
catalog-tag-screenshot = Для красивых снимков

## When a project last changed (sooner ones: ui-ago-…)
catalog-ago-months = { $n } { $n ->
        [one] месяц
        [few] месяца
       *[many] месяцев
    } назад
catalog-ago-years = { $n } { $n ->
        [one] год
        [few] года
       *[many] лет
    } назад

## Checked before it goes in: what it would break
catalog-checking = Проверяю…
