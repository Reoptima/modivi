# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Спеціальні можливості
access-about = Як Modivi показує текст, кольори й рух. «{ common-as-system }» — так, як налаштовано на комп’ютері.

## The choices of a part ({ common-as-system } comes first)
access-on = Увімк.
access-off = Вимк.
# «Меньше движения»: always less motion, or never.
access-always = Завжди
access-never = Ніколи

## The parts of the section
access-contrast = Контрастний режим
    .text = Чіткі кольори: текст, рамки й значки видно краще.
# Under a part's choices, when the system has it on now.
access-contrast-system = У системі зараз увімкнено високий контраст.
access-text = Розмір тексту
    .text = Усе у вікні стає більшим: текст, кнопки, значки.
    .keys = Розмір змінюють і клавіші: { $key } із плюсом або мінусом, { $key } і 0 — як у системі.
# $n: the system's text size in per cent.
access-text-system = У системі текст більший за звичайний: { $n }%.
access-calm = Менше руху
    .text = Вікна й списки з’являються одразу, без плавних рухів.
access-calm-system = У системі зараз вимкнено ефекти анімації.
access-calm-playful = Вимикає й грайливі анімації з розділу «{ setup-title }».
access-messages = Повідомлення
    .text = Унизу вікна з’являється повідомлення про те, що зроблено, і кнопка «{ windows-undo }».
access-stay = Повідомлення не зникають самі
    .tip = Повідомлення залишиться, доки не натиснеш «{ windows-toast-hide }».
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Показувати стільки, скільки сповіщення системи: { $n } { $n ->
        [one] секунду
        [few] секунди
       *[many] секунд
    }
access-reader = Програми екранного доступу
access-reader-windows = Modivi працює з програмами екранного доступу: NVDA, JAWS, Екранний диктор.
access-reader-mac = Modivi працює з програмою екранного доступу VoiceOver.
access-reader-linux = Modivi працює з програмою екранного доступу Orca.
access-reader-on = Зараз працює програма екранного доступу.

## The welcome, shown once when the system has something of it on
access-welcome-lead = У системі ввімкнено:
# The tick under each thing the system has on.
access-welcome-use = Використовувати в Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Використовувати в Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = Сповіщення видно довше: { $n } { $n ->
        [one] секунду
        [few] секунди
       *[many] секунд
    }
    .text = Повідомлення Modivi теж буде видно довше.
access-welcome-reader = Працює програма екранного доступу
access-welcome-later = Усе це можна змінити потім: «{ main-nav-more }» → «{ access-title }»
access-welcome-go = Продовжити
