<h1 align="center">
<a href="https://www.youtube.com/watch?v=m1NgAE_-I2c">
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/cover-en.webp">
  <img src="docs/readme/cover-en.gif" width="1080" alt="Modivi — менеджер модов и миров для Minecraft: Java Edition. Деревня в 3D, карта, список модов, настройка зума и картинка сборки.">
</picture>
</a>
</h1>

<p align="center">
  <a href="https://github.com/Reoptima/modivi/releases/latest">Скачать</a> &nbsp; · &nbsp; <a href="https://modivi.me/ru.html">Сайт</a> &nbsp; · &nbsp; <a href="https://www.youtube.com/watch?v=m1NgAE_-I2c">▶ Трейлер (2:02)</a> &nbsp; · &nbsp; <a href="#установка">Установка</a> &nbsp; · &nbsp; <a href="#справочник">Справочник</a> &nbsp; · &nbsp; <a href="#поддержать-modivi">Поддержать</a> &nbsp; · &nbsp; <a href="README.md">English</a>
</p>

<p align="center">
  <a href="news/0.1.2/ru.md"><img src="docs/readme/version.svg" alt="Версия 0.1.2"></a>
  <a href="LICENSE"><img src="docs/readme/license.svg" alt="GPL-3.0-or-later"></a>
  <a href="https://github.com/Reoptima/modivi/actions/workflows/build.yml"><img src="https://github.com/Reoptima/modivi/actions/workflows/build.yml/badge.svg" alt="Статус сборки"></a>
</p>

**Modivi — менеджер модов и миров для Minecraft: Java Edition.** Он обновляет моды и находит, что мешает запуску игры. Ещё он открывает сохранённые миры в 3D, делает их копии и уменьшает размер. Modivi работает с папками вашего лаунчера. Переносить игру и заводить аккаунт не нужно.

**Загрузчики** &nbsp; Fabric · Quilt · NeoForge · Forge &nbsp; · &nbsp; [Совместимые лаунчеры](#установка)

## Обновить моды разом

Выберите все обновления или отметьте только нужные. Перед установкой Modivi проверит выбранные версии на известные конфликты. «Обновить все» пропускает отключённые и закреплённые моды.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/update.webp">
  <img src="docs/readme/update.gif" width="900" alt="На главной — карточка «8 mods can be updated». В окне видны новые версии и мод, который пока нельзя обновить из-за конфликта с Iris. После обновления появляется кнопка отмены.">
</picture>

[Обновления, закрепление и откат версий](docs/ru/my-mods.md) · [Как восстановить файлы](docs/ru/history.md)

## Что мешает запуску игры

В этой сборке для Waystones не хватает библиотеки Balm, а Zoomify рассчитан на другую версию Minecraft. Modivi предлагает скачать библиотеку и заменить неподходящий файл. Перед подтверждением видно, что изменится.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/fix.webp">
  <img src="docs/readme/fix.gif" width="900" alt="В тестовой сборке найдены дубликат Sodium, отсутствующая библиотека Balm и неподходящая версия Zoomify. После проверки исправлений карточка становится зелёной.">
</picture>

Если подходящей версии нет, Modivi может предложить отключить мод. [Что проверяет Modivi](docs/ru/check.md)

## Заглянуть в сохранённый мир

На карте в Modivi выберите место и откройте его в 3D. Опустите границу среза, чтобы увидеть комнату под крышей и заглянуть в сундук. Запускать Minecraft для этого не нужно.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/inside.webp">
  <img src="docs/readme/inside-motion.webp" width="900" alt="Срез по высоте открывает комнату под крышей. В сундуке видны яблоки, хлеб, картофель и изумруды.">
</picture>

[▶ Мир в 3D за 28 секунд](https://modivi.me/docs/readme/world.mp4) · [Карта, честная игра и 3D](docs/ru/worlds.md)

<details>
<summary><strong>Как выглядят расчёт портала и сделки жителей</strong></summary>

Поставьте предпросмотр портала. Modivi рассчитает, где построить второй портал в Незере. Сам мир при этом не меняется.

![Примерка портала и координаты для второй стороны в окне Modivi](docs/readme/portal.webp)

У жителя можно посмотреть профессию и доступные сделки. Здесь рыбак покупает нити за изумруды.

![Окно рыбака с текущими предложениями и уровнями торговли](docs/readme/trade.webp)

</details>

## Посмотреть достижения и собрать итоги мира

Вкладка **«Достижения»** в окне мира показывает, что каждый игрок получил в игре и её модах и чего не хватает до остального. Если для достижения нужно несколько мобов, биомов или вещей, видна каждая часть, а биом на разведанной земле открывается на карте.

<img src="docs/screenshots/ru-advancements.webp" width="900" alt="Вкладка «Достижения» в мире из примера «Путешествие»: что почти готово и каких мобов не хватает до открытого достижения.">

**«Итоги мира»** собирают в одну картинку вид из мира, его цифры и выбранные достижения. Вид находит Modivi, или его можно выбрать самому в 3D. Картинку можно скопировать в чат или сохранить в «Загрузки».

<img src="docs/screenshots/ru-recap.webp" width="900" alt="«Итоги мира» в мире из примера: готовая картинка, цифры с галочками и фоны на выбор.">

Мир сервера из папки на вашем компьютере открывается так же, только для просмотра. [Достижения и итоги](docs/ru/worlds.md#окно-мира-карта-достижения-обрезка-и-копии) · [Мир своего сервера](docs/ru/together.md#свой-сервер-бета)

## Уменьшить размер мира

Карта показывает, где игроки проводили время. Красным отмечены чанки, которые уберёт выбранный режим. В этом примере размер местности можно уменьшить с **349 до 190 МБ** или примерно до **17 МБ**.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/map-en.webp">
  <img src="docs/readme/map-en.gif" width="900" alt="Смена режимов обрезки меняет красную область и оценку размера данных местности.">
</picture>

**Проверьте, что в красную область не попали постройки.** При следующем посещении игра создаст эти участки заново. Исходные файлы останутся в резервной копии, которая тоже занимает место.

[Правила обрезки](docs/ru/worlds.md) · [Возврат из копии](docs/ru/history.md)

Modivi умеет и копировать мир целиком: в такой же zip, какой делает сама игра кнопкой «Создать резервную копию». Из копии мир можно вернуть. Нынешний мир при этом не пропадёт: он останется в «Что менял Modivi». [Копии мира](docs/ru/worlds.md#окно-мира-карта-достижения-обрезка-и-копии)

<details>
<summary><strong>Как выглядит возврат мира из истории</strong></summary>

Здесь обрезку отменяют на тестовой копии мира. В истории видна запись об обрезке, затем окно подтверждения и карта восстановленного мира.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/restore.webp">
  <img src="docs/readme/restore.gif" width="900" alt="В истории выбирают обрезку мира Journey и подтверждают возврат. Снова видна карта мира.">
</picture>

</details>

## Изменить настройку мода

Нажмите **Ctrl+K** и введите название настройки. Для поддерживаемых форматов Modivi показывает текущее значение и даёт изменить его без текстового редактора. Перед сохранением можно сравнить старое и новое значения.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/settings.webp">
  <img src="docs/readme/settings.gif" width="900" alt="Поиск находит настройку Zoomify. Зум колёсиком выключают, проверяют изменение и открывают историю.">
</picture>

[Настройки модов и шейдеров](docs/ru/game-and-mods.md) · [Как работает поиск](docs/ru/search.md)

## Передать сборку другу

Отправьте в чат **картинку** со списком версий с Modrinth. Друг вставит её в Modivi и увидит, чего не хватает. В одной сети можно передать сами файлы **по Wi-Fi**. Чтобы добавить к сборке **мир**, сохраните всё в одном файле `.mrpack`.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/share.webp">
  <img src="docs/readme/share.gif" width="900" alt="Показаны картинка сборки, экспорт файла .mrpack и проверка списка перед раздачей по Wi-Fi.">
</picture>

Формат `.mrpack` также поддерживают Prism Launcher и Modrinth App. [Обмен сборками и проверка сервера](docs/ru/together.md)

## Если игра вылетела

Modivi показывает, какие моды выполняли код в момент ошибки и что поменялось с последнего успешного запуска. Упоминание мода в отчёте даёт зацепку. Чтобы проверить догадку, мод можно временно отключить.

![Пример вылета с участием выдуманного мода Map Corner. Видны кнопка для проверки и похожая проблема на GitHub.](docs/screenshots/en-crash.webp)

[Как читать отчёт о вылете](docs/ru/crashes.md)

<details>
<summary><strong>Если модов пока нет</strong></summary>

В «Подобрать моды» укажите, что хочется изменить в игре. Modivi предложит совместимый набор. Для игры в официальном лаунчере он также может поставить Fabric или Quilt отдельной установкой.

![Выбранные цели и набор модов к установке](docs/screenshots/en-pick-mods.webp)

В каталоге можно выбрать отдельный мод и проверить его зависимости до установки.

![Моды, подходящие к версии игры и загрузчику, на выдуманном примере](docs/screenshots/en-catalog.webp)

[Подбор модов](docs/ru/pick-mods.md) · [Каталог Modrinth](docs/ru/find.md)

</details>

## Установка

Скачайте **Modivi-Setup.exe** из [последнего выпуска](https://github.com/Reoptima/modivi/releases/latest) и запустите его на **64-разрядной Windows 10 или 11**. Он устанавливает Modivi только для вас, без прав администратора, и добавляет его в меню «Пуск». В том же выпуске есть Modivi.exe — один файл, который работает без установки. Оба файла пока без цифровой подписи, поэтому при первом запуске Windows может спросить подтверждение: [что нажать](docs/ru/install.md#windows-10-и-11-64-бита). Проверьте, что выбрана нужная игра, прежде чем менять моды.

Modivi работает с установками Minecraft Launcher, Prism Launcher, Modrinth App, CurseForge App и ATLauncher на Windows. Сборки для **Linux** (x86-64) и **macOS** (Apple silicon) лежат в том же выпуске, они экспериментальные. [Другие системы, проверка файла и командная строка](docs/ru/install.md)

## Поддержать Modivi

Если Modivi вам пригодился, [поставьте звёздочку на GitHub](https://github.com/Reoptima/modivi) или расскажите о программе друзьям. Можно также [сообщить об ошибке](https://github.com/Reoptima/modivi/issues) или помочь с [переводом](CONTRIBUTING.md).

Все функции Modivi бесплатны. Поддержать разработку можно на Ko-fi или Patreon.

<a href="https://ko-fi.com/reoptima"><img src="docs/readme/ko-fi.png" width="218" alt="Поддержать Modivi на Ko-fi"></a> &nbsp; <a href="https://www.patreon.com/c/Reoptima"><img src="docs/readme/patreon.svg" width="120" alt="Поддержать Modivi на Patreon"></a>

[Предложить идею](https://github.com/Reoptima/modivi/issues/new?template=idea.yml) · [Как работают напоминания](docs/ru/modivi.md)

## Справочник

**Нужны пошаговые подсказки?** Нажмите <kbd>?</kbd> в Modivi. Встроенная справка отвечает на 24 вопроса и может сразу открыть нужное окно. В обучении можно потренироваться обновлять и возвращать моды без изменения файлов игры.

| Тема | Что посмотреть |
| --- | --- |
| Запуск | [Проверки перед запуском](docs/ru/check.md) · [Вылеты](docs/ru/crashes.md) |
| Установка модов | [Подбор](docs/ru/pick-mods.md) · [Поиск и зависимости](docs/ru/find.md) · [Обновления и версии](docs/ru/my-mods.md) |
| Игра | [Настройки, шейдеры и клавиши](docs/ru/game-and-mods.md) · [Поиск Ctrl+K](docs/ru/search.md) |
| Миры и серверы | [Карта, 3D и обрезка](docs/ru/worlds.md) · [Сборки, Wi-Fi и серверы](docs/ru/together.md) |
| Файлы | [Резервные копии и возврат](docs/ru/history.md) · [Замеры памяти](docs/ru/performance.md) |
| Modivi | [История, обучение и обновления программы](docs/ru/modivi.md) · [Доступность](docs/ru/accessibility.md) · [Установка и CLI](docs/ru/install.md) |

## Технические подробности

Modivi — приложение на Rust и egui. Окно работает на OpenGL. В тесте на Windows 11 с открытой главной страницей Modivi занимал **68–70 МБ** приватной памяти. [Условия замера и другие экраны](docs/ru/performance.md)

<details>
<summary><strong>Где хранятся копии и что можно вернуть</strong></summary>

Перед заменой или удалением Modivi сохраняет файлы в `modivi/backup/` внутри папки игры. Откройте «Что менял Modivi», выберите запись и проверьте список. Если копия неполная, возврат остановится. После удаления копии вернуть её файлы из истории уже нельзя. Возврат файлов также не восстанавливает удалённую запись установки в базе Modrinth App.

[Журнал, очередь и восстановление после сбоя](docs/ru/history.md)

</details>

<details>
<summary><strong>Приватность и сетевые запросы</strong></summary>

В Modivi нет рекламы и телеметрии. Аккаунт Modivi не требуется.

| Сервис | Когда Modivi обращается к нему | Что отправляется |
| --- | --- | --- |
| [Modrinth](https://modrinth.com) | Опознание файлов, обновления, поиск по каталогу, описания, картинки и подбор модов. Не чаще раза в день, пока вы ждёте моды для новой версии Minecraft | Хеши SHA-1 файлов, поисковые запросы и, при включённом «Скрыть установленное», идентификаторы установленных проектов Modrinth |
| [Fabric](https://meta.fabricmc.net), [Quilt](https://meta.quiltmc.org), [NeoForge](https://maven.neoforged.net) и [Forge](https://files.minecraftforge.net) | Проверка обновлений загрузчика или установка Fabric и Quilt. Не чаще раза в день, пока вы ждёте новую версию Minecraft | Запросы списка версий и данных для установки |
| Fabric при любом загрузчике | Получение списка версий Minecraft при переходе на другую версию и не чаще раза в день, пока вы ждёте новую. Для версий до 1.14 или если Fabric недоступен, Modivi обращается к Modrinth | Запрос списка версий |
| Поиск по задачам GitHub | Поиск похожих отчётов о вылете | Слова ошибки и имя метода без локальных путей и имён пользователей |
| [GitHub Releases](https://github.com/Reoptima/modivi/releases) | Проверка обновлений Modivi не чаще раза в день, её можно отключить. Скачивание с GitHub и release-assets.githubusercontent.com начинается по кнопке «Обновить» | Запрос последнего выпуска, а если выбраны бета-версии — списка выпусков, с User-Agent `modivi/<версия>` |
| Форма сообщения об ошибке на GitHub | По кнопке «Сообщить об ошибке»: она открывается в браузере | Версии Modivi, системы, игры и её загрузчика и название лаунчера — в адресе страницы |
| Серверы из `servers.dat` или введённый адрес | Пока открыто окно «Проверить сервер» | Запрос статуса с адресом сервера и номером протокола игры. Если порт не указан, может потребоваться DNS-запрос SRV |
| Локальный сервер (`127.0.0.1` или его `server-ip`) | При открытии «Своего сервера», повторной проверке и перед изменением | Запрос статуса по адресу сервера |

Изображения из описаний модов и выпусков загружаются по указанным там ссылкам, пока открыта соответствующая страница. В Windows антивирус проверяет файлы на вашем компьютере. От его настроек зависит, что он отправляет производителю.

**Обмен по Wi-Fi** идёт внутри локальной сети. Передаются четырёхзначный код, версии игры и загрузчика, число файлов, ссылки на иконки, имена файлов, версии и хеши. Компьютер получателя запрашивает недостающие файлы. Если есть интернет, Modivi может дополнительно сверить хеши с Modrinth. При первой раздаче Windows может запросить доступ к сети.

[Что получает другой игрок](docs/ru/together.md) · [Как проверяются файлы](docs/ru/history.md)

</details>

<details>
<summary><strong>Откуда загружаются файлы и как они проверяются</strong></summary>

Моды с Modrinth загружаются с `cdn.modrinth.com` и сверяются по SHA-1. При проверке совместимости Modivi может прочитать часть JAR или весь файл до установки. Когда Modrinth не отвечает, Fabric API можно получить с `maven.fabricmc.net` и сверить с файлом `.sha1`. Обновления самого Modivi загружаются со страницы выпусков GitHub и сверяются по SHA-256.

[Проверка обновлений и файлов с диска](docs/ru/my-mods.md) · [Обновления программы](docs/ru/modivi.md)

</details>

<details>
<summary><strong>Языки и доступность</strong></summary>

Интерфейс доступен на 12 языках, включая английский, русский, испанский, бразильский португальский, немецкий, французский, польский, турецкий, украинский, японский, корейский и упрощённый китайский. При первом запуске Modivi выбирает язык игры, затем язык системы. Если ни один не поддерживается, используется английский. В меню с глобусом язык можно изменить. Есть управление с клавиатуры, поддержка экранных дикторов, контрастная тема, текст до 200 % и уменьшение движения.

![Контрастный режим и увеличенный текст в Modivi](docs/screenshots/en-access.webp)

[Параметры доступности](docs/ru/accessibility.md)

</details>

<details>
<summary><strong>Сборка из исходников и устройство программы</strong></summary>

Нужен стабильный Rust. В Windows также нужны MSVC и Windows SDK.

```sh
cargo build --release
cargo test --release
```

[Архитектура, сборки и карта кода](ARCHITECTURE.ru.md) · [Участие и переводы](CONTRIBUTING.md) · [Библиотеки и шрифты](THIRD-PARTY-NOTICES.md)

</details>

---

Название — от латинского *modus vivendi*, «способ сосуществования».

Автор Modivi — [Reoptima](https://github.com/Reoptima) · [GPL-3.0-or-later](LICENSE) · [Архитектура](ARCHITECTURE.ru.md) · [Участие](CONTRIBUTING.md)

Мир в демонстрации 3D — [ikalyxa](https://mcmeddon.com/worlds/20240620-ikalyxa) от McMeddon · [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) · [Условия автора](https://mcmeddon.com/terms).

Музыка в обоих роликах — [Digital Lemonade](https://incompetech.com/music/royalty-free/index.html?Search=Search&isrc=USUAN1700010), автор Kevin MacLeod (incompetech.com), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Трек сокращён, громкость выровнена, добавлены плавные переходы.

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

Это не официальный продукт Minecraft. Mojang и Microsoft его не одобряли и к нему отношения не имеют.

Modrinth, Fabric, Quilt, NeoForge, Forge, Prism Launcher, CurseForge и ATLauncher — независимые проекты. Modivi использует их открытые сервисы и файлы.
