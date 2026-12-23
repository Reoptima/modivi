net-link-report = Повідомити про помилку

net-link-wiki = Вікі

net-link-donate = Підтримати автора

net-gb = { $gb } ГБ

net-gb-tenths = { $whole },{ $tenth } ГБ

net-installed = Встановлено: { $files }

net-dep-failed = {" "}(не вдалося встановити те, що для цього потрібно, — { $error })
net-from-fabric = { $name } (з сайту Fabric)

net-already = Уже встановлено

net-installed-unchecked = Встановлено: { $name }. Антивірус не відповів — перевірити цей файл не вдалося.

net-backed-up = Прибрано в резервну копію: { $name }

net-updated = Оновлено: { $name }, версія { $version }

net-disabled = Вимкнено: { $name }
net-enabled = Увімкнено: { $name }

net-restored = Повернуто як було: { $n } { $n ->
        [one] файл
        [few] файли
       *[many] файлів
    }

net-wrote = Записано налаштування: { $file }

net-loader-updated = Оновлено { $loader } до { $version }

net-launcher-switched = Лаунчер переключено на Minecraft { $mc } ({ $loader } { $version })

net-memory-set = Тепер гра може брати до { $gb } ГБ пам’яті

net-failed = збій

net-loader-no-profile = від { $loader } не надійшов опис версії

net-loader-by-hand = { $loader } встановлюється лише власним встановлювачем із сайту { $loader }
# The new loader does not go into a version made by hand ("With friends"). $loader: Fabric Loader or Quilt Loader.
net-loader-unlike = Не вдалося поставити { $loader } у цю версію: її файл влаштований не так, як у встановлювача, і незрозуміло, що в ньому можна змінювати. У ньому нічого не змінено. Звичайну версію поруч поставить встановлювач із сайту { $loader }.

net-no-launcher-profile = у лаунчері немає профілю з версією { $version }

net-no-version = на Modrinth немає версії для { $loader } { $mc }

net-no-version-plain = на Modrinth немає версії для гри { $mc } без модів

net-no-version-any = на Modrinth немає версії для гри { $mc }

net-no-files = у цієї версії немає файлів

net-odd-path = дивний шлях

net-suspicious-link = підозріле посилання: { $url }

net-odd-name = дивна назва файлу: { $file }

net-danger = антивірус знайшов небезпечне в «{ $file }» — цей мод не встановлено

net-github-wait = GitHub просить зачекати хвилину: забагато пошуків поспіль

net-read-enough = прочитано достатньо

net-no-ranges = сервер не віддає файл по частинах

net-before-start = до початку файлу

net-no-size = розмір невідомий

net-unreadable = не вдалося прочитати

net-file-failed = { $name }: { $why }
net-why-offline = зник інтернет. «Повторити» продовжить з того місця, де обірвалося.
net-why-broke = зв'язок обривався тричі. «Повторити» продовжить з того місця, де обірвалося.
net-why-broke-parts = зв'язок обривався тричі. «{ queue-parts }» продовжить з того місця, де обірвалося.
net-why-down = { $site } зараз не відповідає. Спробуй за кілька хвилин.
net-why-closed = { $site } не пускає з цієї мережі.
net-why-gone = цього файлу більше немає на { $site }.
net-why-spoilt = файл двічі прийшов пошкодженим.
net-why-full = на диску не вистачає місця.
net-why-denied = немає права записувати в теку гри.
net-why-locked = файл зайнятий іншою програмою — найімовірніше, грою або лаунчером.
net-why-stopped = зупинено.
net-say-net = немає зв'язку з { $site }. Перевір інтернет.
net-say-down = { $site } зараз не відповідає. Спробуй за кілька хвилин.
net-say-closed = { $site } не пускає з цієї мережі.
net-say-busy = { $site } просить зачекати хвилину: забагато запитів поспіль.
net-say-old = { $site } більше не відповідає цій версії Modivi. Онови Modivi.
net-say-clock = не вдається перевірити, що це { $site }: схоже, годинник комп'ютера показує не той час. Сьогодні на ньому { $day }.{ $month }.{ $year }. Перевір дату й час.
net-say-swapped = щось між Modivi та { $site } підміняє з'єднання: найчастіше антивірус, шкільна або робоча мережа. Спробуй з іншої мережі.
net-say-gone = на { $site } цього немає: можливо, його прибрали.
net-say-odd = { $site } відповів щось незрозуміле. Спробуй ще раз трохи згодом.

net-install-made = У лаунчері Minecraft з’явилася інсталяція «{ $name }»
net-install-there = Інсталяція «{ $name }» уже є в лаунчері Minecraft
net-install-removed = Інсталяцію «{ $name }» прибрано: її тека в копіях Modivi
net-install-gone = У лаунчері Minecraft немає інсталяції «{ $name }»
net-install-open = Спершу закрий гру в інсталяції «{ $name }»
net-install-made-in = У { $launcher } з’явилася інсталяція «{ $name }»
net-install-folder = Тека «{ $path }» уже зайнята: дай інсталяції іншу назву
net-install-unsafe = Теку «{ $path }» Modivi повністю не прибере: це не тека однієї гри. Прибери інсталяцію в самому лаунчері Minecraft, а теку розбери сам

net-settings-stale = Налаштування у файлі «{ $file }» змінилися. Я залишив їх як є. Відкрий налаштування знову.

# Old queued settings write without the original fingerprint.
net-settings-legacy = Старе завдання не має початкової версії. Знову відкрий налаштування й повтори зміну.
