[English](README.md) · [Modivi](../README.ru.md)

# Сайт Modivi

Сайт ещё не опубликован. Его адрес будет https://modivi.me/. Чтобы посмотреть сайт, откройте [index.html](index.html?lang=ru) из своей копии репозитория в браузере. На самом GitHub эта ссылка показывает исходный код. Оставьте рядом папки `site/`, `docs/` и `news/`. Запускать сервер не нужно.

[![Главная страница Modivi](assets/home-ru.jpg)](index.html?lang=ru)

[Что нового](updates-ru.html) · [Справка](guides/ru.html) · [Первый выпуск в разработке](../news/0.1.0/ru.md)

## Обновление сайта

Ролики, картинки и кнопка Ko-fi берутся из локальных файлов. GitHub и Ko-fi открываются по нажатию. Авторы и условия использования материалов указаны в [README проекта](../README.ru.md).

После изменения справки или статей «Что нового» выполните `node site/build-pages.cjs` из корня репозитория с Node.js 24 и доступным пакетом `marked` 17. Скрипт обновит страницы на русском и английском.

`node site/publish.cjs` собирает сайт для публикации в папку `_site/`: страницы, нужные им картинки из `docs/` и `news/`, `robots.txt` и `sitemap.xml`. Кроме Node.js ему ничего не нужно. Скрипт проходит по всем ссылкам и кнопкам и останавливается, если ссылка или картинка никуда не ведёт. Ссылки на остальные файлы проекта ведут на GitHub.

`assets/og.jpg` (1200×630) — картинка в превью ссылок, сделана из `docs/readme/cover-en.webp`.

## Первая публикация

Порядок важен: GitHub просит добавить домен в репозиторий до создания записей DNS, а пока Pages не включён, workflow завершается ошибкой.

1. **Подтвердите домен.** В настройках аккаунта GitHub (не репозитория) откройте **Pages → Add a domain** и введите `modivi.me`. Создайте запись TXT, которую покажет GitHub, нажмите **Verify** и не удаляйте эту запись.
2. **Включите Pages.** В репозитории откройте **Settings → Pages**. В разделе **Build and deployment** выберите **Source: GitHub Actions**. В поле **Custom domain** введите `modivi.me` и нажмите **Save**. Файл `CNAME` не нужен.
3. **Создайте записи DNS** в Cloudflare, у каждой — **DNS only**. Другие записи A, AAAA и CNAME для этих двух имён удалите.

   | Тип | Имя | Значение |
   | --- | --- | --- |
   | A | `@` | `185.199.108.153` |
   | A | `@` | `185.199.109.153` |
   | A | `@` | `185.199.110.153` |
   | A | `@` | `185.199.111.153` |
   | AAAA | `@` | `2606:50c0:8000::153` |
   | AAAA | `@` | `2606:50c0:8001::153` |
   | AAAA | `@` | `2606:50c0:8002::153` |
   | AAAA | `@` | `2606:50c0:8003::153` |
   | CNAME | `www` | `reoptima.github.io` |

4. **Опубликуйте сайт.** Откройте **Actions → Website → Run workflow**, ветка `main`.
5. **Включите HTTPS.** Когда в **Settings → Pages** пройдёт проверка DNS и будет готов сертификат, отметьте **Enforce HTTPS**. Изменения DNS могут занять до 24 часов.

Значения взяты из документации GitHub: [свой домен](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site), [подтверждение домена](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages).

## После изменений

Закоммитьте их в `main` и снова запустите workflow **Website**. Сам по себе сайт не публикуется.

## После выпуска Modivi

Кнопки скачивают файлы последнего выпуска с GitHub. Пока первого выпуска нет, на сайте написано, что он готовится.

1. Опубликуйте выпуск на GitHub и проверьте, что в нём есть `Modivi.exe`, `modivi-linux-x86_64.tar.gz`, `Modivi-macos.dmg`, `Modivi-macos.zip` и `SHA256SUMS.txt`.
2. Впишите его версию в [release.js](release.js): `version:'0.1.0'`. От этой строки зависят кнопки и отметки в «Что нового».
3. Выполните `node site/build-pages.cjs` и `node site/publish.cjs`, обновите сведения о выпуске в README проекта, сделайте коммит и запустите workflow **Website**.
4. Проверьте скачивание на опубликованном сайте.
