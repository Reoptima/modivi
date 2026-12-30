scan-profile-plain = { $mc } — без модів

scan-profile = { $mc } — { $loader } { $version }

scan-loader-none = гра без модів

scan-file-not-pack = це не пакет

scan-file-broken = файл пошкоджено
# Temporary read failure during a scan, also shown when sharing.
scan-unread = Не вдалося прочитати { $file }. Повтори перевірку трохи згодом.
scan-unread-short = Файл поки не вдалося прочитати

scan-file-not-resourcepack = це не пакет ресурсів (може, це архів, усередині якого лежать пакети)

scan-file-not-shader = це не шейдер

scan-file-not-datapack = це не пакет даних
# A plugin of a Paper or Spigot server put among the mods.
scan-plugin-not-mod = це плагін для серверів Paper і Spigot, а не мод

scan-folder-mods = моди

scan-folder-packs = пакети ресурсів

scan-folder-shaders = шейдери

scan-folder-datapacks = пакети даних
scan-folder-plugins = плагіни

scan-folder-world = пакети даних світу «{ $world }»

scan-fix-remove = Прибрати

scan-fix-remove-old = Прибрати стару

scan-fix-remove-name = Прибрати «{ $name }»

scan-fix-update = Оновити «{ $name }»

scan-fix-loader = Оновити { $loader } до { $version }

scan-fix-download = Завантажити «{ $name }»

scan-fix-replace = Замінити на { $version }

scan-library-off = Для роботи модів потрібен «{ $name }». Зараз він вимкнений.
scan-library-choice = Не вдалося вибрати мод для «{ $mod }». Перевір вимкнені моди в списку.
scan-enable-changed = Не вдалося ввімкнути мод. Перевір гру та файли ще раз.
scan-fix-enable = Увімкнути «{ $name }»
scan-fix-off = Вимкнути «{ $name }»
scan-fix-keep-on = Залишити ввімкненим

scan-fix-config-back = Повернути як було

scan-fix-config-reset = Скинути налаштування

scan-loader-new = Вийшла нова версія { $loader }: { $version } (у тебе { $have }). Оновлювати не обов’язково, але деякі нові моди її вимагають.
# The same, for a version whose name is not its installer's: made by hand, it may have arguments and libraries of its own.
scan-loader-new-own = Вийшла нова версія { $loader }: { $version } (у тебе { $have }). Схоже, цю версію гри налаштовували вручну. Modivi її не змінює, щоб не зникло те, що до неї додали: встановлювач із сайту поставить нову поруч, уже без цього. Оновлювати не обов’язково, але деякі нові моди її вимагають.

scan-loader-new-other = Вийшла нова версія { $loader }: { $version } (у тебе { $have }). Її ставить { $launcher }: оновити можна в налаштуваннях інсталяції. Оновлювати не обов’язково, але деякі нові моди її вимагають.
scan-loader-new-server = Вийшла нова версія { $loader }: { $version } (у сервера { $have }). Оновити її можна тим самим встановлювачем, яким ставили сервер. Оновлювати не обов’язково, але деякі нові моди її вимагають.

scan-stray = У теці «{ $folder }» лежить «{ $file }» — гра такі файли не бачить. Найімовірніше, він там зайвий.
scan-nested = У теці «{ $folder }» усередині «{ $mods }» { $n ->
        [one] лежить { $n } мод
        [few] лежать { $n } моди
       *[many] лежить { $n } модів
    } — гра не бере моди з тек усередині «{ $mods }».

scan-config-broken = Зламалися налаштування «{ $name }» (файл «{ $file }», рядок { $line }). Через це гра може не запуститися.

scan-config-broken-file = Зламався файл налаштувань «{ $file }» (рядок { $line }). Через це гра може не запуститися.

scan-twice = «{ $name }» встановлено двічі. Гра візьме тільки одну копію — стару краще прибрати.

scan-not-a-mod = «{ $file }» не схожий на мод — гра його не завантажить.

scan-not-a-mod-why = «{ $file }» не схожий на мод — гра його не завантажить ({ $why }).

scan-wrong-loader = «{ $name }» створено для { $wants }. У вибраній версії гри з { $have } він не працюватиме.
# Multiple loaders and no reliable last launch.
scan-choose-game = Вибери версію гри вгорі вікна, щоб перевірити моди. Не вдалося дізнатися, яку версію запускали останньою.

scan-server-only = «{ $name }» потрібен лише для серверів — у звичайній грі він нічого не робить.
scan-client-only = «{ $name }» — клієнтський мод: на сервері він зайвий і може не дати серверу запуститися.
scan-client-skipped = «{ $name }» — клієнтський мод: сервер його не завантажує. Він не заважає, але тут зайвий, можна прибрати.

scan-dep-missing = Для «{ $name }» потрібен ще один мод — «{ $mod }»{ $count ->
        [0] {""}
       *[other] {" "}(версії { $rule })
    }, а його немає.{ $search ->
        [failed] {" "}Знайти його на Modrinth не вдалося — пошукай за назвою.
        [unfit] {" "}Відповідної версії для твоєї гри на Modrinth немає.
       *[other] {""}
    }

scan-wrong-game = «{ $name }» зроблено для іншої версії гри (потрібна { $rule }, у тебе { $have }).

scan-dep-version = Для «{ $name }» потрібна інша версія «{ $dep }»: потрібна { $rule }, а стоїть { $have }.{ $installer ->
        [yes] {" "}Онови { $dep } через його встановлювач.
       *[no] {""}
    }
# One version of $mod can be put in for the mods that need it, and it does not suit $name. $rule: the versions $name takes;
# $other: the version the others take.
scan-dep-apart = «{ $name }» працює лише з іншою версією мода «{ $mod }»: йому потрібна { $rule }, а решті модів підходить { $other }. Разом із ними він не запуститься.
scan-dep-optional = «{ $name }» працює не з будь-якою версією «{ $dep }»: підійде { $rule }, а стоїть { $have }. З обома разом гра не запуститься.

scan-rule-or = {" "}або{" "}

scan-breaks = «{ $name }» і «{ $other }» не працюють разом — так пише автор. Залиш щось одне.

scan-conflicts = «{ $name }» і «{ $other }» можуть погано працювати разом — так пише автор.

scan-incompatible = «{ $name }» і «{ $other }» не працюють разом (так указано на Modrinth). Залиш щось одне.
# The code of one mod calls what the other has not got in this version: the one that is to be put in; or the one that is here, when only a newer one has it. $name, $version: the mod that calls; $other, $new: the other and that version of it. $sure: 1 it does not start without it, 0 it can do without that mod.
scan-gone = { $sure ->
    [1] «{ $name }» { $version } користується частинами «{ $other }», яких у версії { $new } немає.
   *[0] «{ $name }» { $version } користується частинами «{ $other }», яких у версії { $new } немає, і може працювати з помилками.
}

scan-unused-library = «{ $name }» — бібліотека для інших модів, але зараз вона нікому не потрібна. Її можна прибрати.

scan-bad-file = У теці «{ $folder }» лежить «{ $file }»: { $problem }.

scan-datapack-format = Пакет даних «{ $name }» у світі «{ $world }» зроблено для іншої версії гри — може не працювати (формат { $lo }–{ $hi }, потрібен { $want }).

scan-pack-format = { $state ->
        [on] Гра вважає, що пакет ресурсів «{ $name }» зроблено для іншої її версії, і під час запуску вимкне його. Можна залишити його ввімкненим, але частина зображень може виглядати неправильно
       *[off] Пакет ресурсів «{ $name }» зроблено для іншої версії гри — частина зображень може виглядати неправильно
    }{ $told ->
        [no] {""}
       *[yes] {" "}(формат { $lo }–{ $hi }, потрібен { $want })
    }.

scan-pack-missing = Пакет ресурсів «{ $name }» увімкнено в грі, але його файлу немає. Під час запуску гра сама прибере його зі списку.

scan-project-gone = Мод «{ $name }» повністю зник з Modrinth, хоча раніше там був. Так буває, коли в моді знаходять вірус, — або автор просто видалив його. Краще прибери, поки не дізнаєшся, у чому річ.

scan-version-gone = Твою версію мода «{ $name }» прибрали з Modrinth. Зазвичай так прибирають старі версії, але іноді — версії з вірусами. Краще постав іншу.

scan-unknown-origin = Не знаю, звідки мод «{ $name }»: на Modrinth такого файлу немає. Це файл із CurseForge, GitHub чи сайту автора? Тоді все гаразд. Якщо не знаєш, звідки він, — краще прибери.

scan-world-lacking = У { $place } грали з модом «{ $name }», а { $state ->
        [off] зараз він вимкнений
       *[missing] зараз його немає
    }. Якщо зайти туди без нього, усе, що з нього там є, зникне назавжди.

scan-overlap = «{ $pack }» замінює { $n } { $n ->
        [one] картинку
        [few] картинки
       *[many] картинок
    } з «{ $other }». Це нормально — так паки й працюють.

scan-keep-fits = ця версія підходить і для нової

scan-keep-likely = найімовірніше, запуститься й так

scan-keep-unknown = його немає на Modrinth — перевір на сайті автора
