server-title = Перевірити сервер

server-about = Питаю сервери з твого списку в грі («Гра в мережі») і той, чию адресу впишеш, — так само, як їх питає сама гра. І тільки поки відкрите це вікно.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Адреса сервера
    .hint = Адреса сервера: play.example.org або 192.168.1.5
    .check = Перевірити

server-empty = У грі поки немає серверів.

server-empty-how = Впиши адресу вище або додай сервер у самій грі: натисни «Гра в мережі», а там «Додати сервер». Потім натисни тут «{ common-check-again }».

server-asking = Питаю сервер…

server-again = { common-check-again }
    .tip = Спитати всі сервери ще раз. Список серверів теж прочитаю заново.

server-verdict-in = Пустить

server-verdict-version = Версія підходить

server-verdict-maybe = Може не пустити

server-verdict-out = Не пустить

server-verdict-gone = Не відповідає

server-no-name = Такої адреси немає. Перевір, чи правильно вона записана в грі.

server-closed = Сервер не відповідає: він вимкнений, або в нього інша адреса чи [порт](term-port).

server-silent = За цією адресою щось є, але відповідає воно не як сервер Minecraft.

server-same-game = Версія гри та сама: { $version }.
    .named = Версія гри та сама: { $version } ({ $server }).

server-other-game = На сервері версія { $theirs }, а в тебе { $mine }. Гра скаже «Несумісна версія!»: потрібна та сама версія, що на сервері.
    .unnamed = На сервері інша версія гри, а в тебе { $mine }. Гра скаже «Несумісна версія!»: потрібна та сама версія, що на сервері.

server-players = Грають: { $online } з { $max }.
    .only = Грають: { $online }.
    .hidden = Скільки на ньому гравців, сервер не каже.

server-players-names = Грають: { $online } з { $max } — { $names }.
    .only = Грають: { $online } — { $names }.

server-full = Сервер повний: пустить, коли хтось вийде.

server-other-loader = На сервері моди для { $theirs }, а в тебе { $mine }: з такими модами туди не зайти.

server-mods-none = На сервері немає модів, які потрібні і в грі.

server-mods-same = Усі моди сервера є і в тебе, у тих самих версіях ({ $n }).

server-mods-missing = У тебе немає модів, які є на сервері ({ $n }): { $names }.

server-get = Поставити те, чого бракує ({ $n })
    .tip = Знайду ці моди на Modrinth, у тій самій версії, що на сервері, і спитаю, що поставити.

server-get-looking = Шукаю на Modrinth…
server-refused = Минулого разу сервер не пустив: забракло { $n } { $n ->
        [one] мода
       *[other] модів
    }
server-refused-get = Поставити
    .tip = Знайти ці моди на Modrinth для твоєї гри й запитати, що поставити

server-mod-other = { $name }: на сервері { $theirs }, у тебе { $ours }.

server-mod-versions = Інші версії
    .tip = Усі версії цього мода: можна поставити ту, що на сервері.

server-mods-cut = Сервер надіслав не весь список модів: він задовгий. Перевірив те, що прийшло.

server-neoforge = Сервер на NeoForge: які на ньому моди, він заздалегідь не каже. Перевірив тільки версію гри. Список модів зазвичай є на сайті сервера або в його власника.

server-no-mods = Сервер не каже, які на ньому моди: так роблять звичайні сервери й сервери на Fabric. Перевірив тільки версію гри. Список модів зазвичай є на сайті сервера або в його власника.

server-ms = Відгук: { $ms } мс

server-get-title = Поставити моди для сервера «{ $server }»?
    .ok = Поставити

server-get-note = Моди беру тільки з Modrinth і звіряю кожен файл.

server-group-same = Немає в тебе — завантажити з Modrinth ту саму версію, що на сервері

server-group-near = Такої версії на Modrinth немає — поставити іншу? Сервер може не пустити з нею.
server-group-newest = Забракло для сервера — нова версія для твоєї гри

server-get-line = { $name } { $version }

server-near-line = { $name }: на сервері { $theirs }, на Modrinth є { $ours }

server-get-not-found = Не знайшов на Modrinth для твоєї гри ({ $n }): { $names }. Спитай у власника сервера, де їх узяти: часто в сервера є свій файл збірки. Якщо зараз немає інтернету, спробуй пізніше.

server-get-none = Не знайшов цих модів на Modrinth для твоєї гри. Попроси у власника сервера файл його збірки.
