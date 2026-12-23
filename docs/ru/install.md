[English](../en/install.md) · [Назад к README](../../README.ru.md)

# Установка и командная строка

## Windows 10 и 11 (64 бита)
Скачайте `Modivi.exe` из [последнего выпуска](https://github.com/Reoptima/modivi/releases/latest) и запустите.
Установщик не нужен.

- **Первый запуск.** У файла пока нет цифровой подписи, поэтому Windows может остановить его сообщением «Система Windows
  защитила ваш компьютер». Если вы скачали файл из выпусков этого репозитория, нажмите **Подробнее**, затем
  **Выполнить в любом случае** (в английской Windows — **More info** и **Run anyway**;
  [Microsoft](https://learn.microsoft.com/ru-ru/windows/apps/package-and-deploy/smartscreen-reputation)).
- **Интеллектуальное управление приложениями в Windows 11** (Smart App Control), если оно включено, может заблокировать
  программу без подписи, а исключения для одной программы в нём нет
  ([Microsoft](https://support.microsoft.com/ru-ru/windows/smart-app-control-frequently-asked-questions-285ea03d-fa88-4d56-882e-6698afdb7003)).

## Проверка скачанного файла
В каждом выпуске есть файл `SHA256SUMS.txt` с контрольными суммами остальных. Если сумма вашего файла совпала с суммой в
его строке, это тот самый файл, что был выложен. Выполните команду в папке со скачанным файлом:

| Система | Команда |
| --- | --- |
| Windows (PowerShell) | `Get-FileHash Modivi.exe` |
| macOS | `shasum -a 256 Modivi-macos.dmg` |
| Linux | `sha256sum modivi-linux-x86_64.tar.gz` |

Заглавные и строчные буквы не различаются. Если суммы разные, удалите файл и скачайте его снова.

## Linux и macOS (экспериментально)
Эти сборки делает GitHub Actions, и они проходят те же тесты. Сборку для macOS проверили на одном Mac (Apple M5,
macOS 27), а сборку для Linux в реальной игре ещё никто не проверял. Пожалуйста, [сообщите](../../../../issues), как
прошло.

- **Linux (x86-64):**
  - распакуйте `modivi-linux-x86_64.tar.gz` и запустите `./modivi`;
  - нужны OpenSSL 3 и X11 или Wayland; для окна выбора файла — портал рабочего стола (`xdg-desktop-portal`) или zenity;
  - игра ищется в `~/.minecraft`, а для лаунчера из Flatpak — в `~/.var/app/com.mojang.Minecraft/.minecraft`;
  - инстансы других лаунчеров: Prism Launcher — в `~/.local/share/PrismLauncher` или в его папке из Flatpak,
    ATLauncher — в `~/.local/share/atlauncher`, CurseForge — в `~/Documents/curseforge/minecraft`.
- **macOS 11+ (Apple silicon — M1 и новее):**
  - откройте `Modivi-macos.dmg` и перетащите Modivi на папку «Программы» рядом с ним (она может называться
    Applications). Либо распакуйте `Modivi-macos.zip` и перенесите Modivi в «Программы». Запускайте уже оттуда;
  - приложение не подписано сертификатом Apple Developer ID и не заверено в Apple (нотаризация), поэтому при первом
    запуске macOS его останавливает. Как открыть, зависит от версии macOS:
    - **macOS 15 Sequoia и новее:** нажатие с Control → **Открыть** эту проверку больше не обходит
      ([Apple](https://developer.apple.com/news/?id=saqachfa)). Откройте Modivi один раз и закройте предупреждение
      кнопкой **Готово** (Done). Не нажимайте выделенную кнопку, которая предлагает отправить Modivi в корзину (Move to
      Bin): после неё приложение придётся копировать заново. Затем, в течение примерно часа, откройте **Системные
      настройки → Конфиденциальность и безопасность**, прокрутите до раздела **Безопасность**, нажмите
      **Все равно открыть** у сообщения о Modivi (на одной из страниц Apple эта кнопка названа «Подтвердить вход») и
      подтвердите: предупреждение появится снова с кнопкой **Открыть**, и macOS спросит пароль входа. После этого Modivi открывается как любая другая программа (Apple:
      [Открытие приложения от неизвестного разработчика на Mac](https://support.apple.com/ru-ru/guide/mac-help/mh40616/mac),
      [Безопасное открытие приложений на компьютере Mac](https://support.apple.com/ru-ru/102445));
    - **macOS 14 Sonoma и более ранние:** в Finder нажмите на Modivi с Control, выберите **Открыть**, затем ещё раз
      **Открыть** ([Apple, macOS 14](https://support.apple.com/ru-ru/guide/mac-help/mh40616/14.0/mac/14.0));
    - **если macOS пишет, что программа Modivi повреждена и её нельзя открыть**, кнопки **Все равно открыть** для
      неё нет. Причиной Apple называет изменённый или повреждённый файл, поэтому сначала
      [проверьте скачанное](#проверка-скачанного-файла). Если сумма совпала, эта команда снимает отметку, которую macOS
      ставит на скачанные файлы и из-за которой проверяет программу
      ([служба технической поддержки разработчиков Apple](https://developer.apple.com/forums/thread/713051)):
      `xattr -dr com.apple.quarantine /Applications/Modivi.app`. Делайте так только с копией из выпусков этого
      репозитория;
  - игра ищется в `~/Library/Application Support/minecraft`, инстансы Prism Launcher — в
    `~/Library/Application Support/PrismLauncher`, CurseForge — в `~/Documents/curseforge/minecraft`.

Приписка автора: сборке для macOS нужны эти шаги потому, что подпись сертификатом Developer ID и заверение в Apple
требуют платного участия в Apple Developer Program — 99 долларов США в год (в разных странах цена своя,
[Apple](https://developer.apple.com/programs/enroll/)); создать сертификат Developer ID может только владелец
учётной записи участника ([Apple](https://developer.apple.com/developer-id/)). Если проект получит поддержку, я оплачу
участие, и сборка для macOS будет открываться как любая другая скачанная программа: после обычного вопроса macOS и без
похода в настройки.

## Командная строка
```
Modivi.exe --check                  # все проверки текстом, без окна
Modivi.exe "D:\Games\.minecraft"    # открыть другую папку игры (подойдёт и игровая папка инстанса)
```
