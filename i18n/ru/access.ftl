# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Специальные возможности
access-about = Как Modivi показывает текст, цвета и движение. «{ common-as-system }» — так, как настроено на компьютере.

## The choices of a part ({ common-as-system } comes first)
access-on = Вкл
access-off = Выкл
# «Меньше движения»: always less motion, or never.
access-always = Всегда
access-never = Никогда

## The parts of the section
access-contrast = Контрастный режим
    .text = Чёткие цвета: текст, рамки и значки видны лучше.
# Under a part's choices, when the system has it on now.
access-contrast-system = В системе сейчас включён высокий контраст.
access-text = Размер текста
    .text = Всё в окне становится крупнее: текст, кнопки, значки.
    .keys = Размер меняют и клавиши: { $key } с плюсом или минусом, { $key } и 0 — как в системе.
# $n: the system's text size in per cent.
access-text-system = В системе текст крупнее обычного: { $n }%.
access-calm = Меньше движения
    .text = Окна и списки появляются сразу, без плавных движений.
access-calm-system = В системе сейчас выключены эффекты анимации.
# In the card «Меньше движения»: it stills the playful animations of «Настройки» too.
access-calm-playful = Выключает и игривые анимации из раздела «{ setup-title }».
access-messages = Сообщения
    .text = Внизу окна появляется сообщение о том, что сделано, с кнопкой «{ windows-undo }».
access-stay = Сообщения не исчезают сами
    .tip = Сообщение останется, пока не нажмёшь «{ windows-toast-hide }».
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Показывать столько, сколько уведомления системы: { $n } { $n ->
        [one] секунду
        [few] секунды
       *[many] секунд
    }
access-reader = Программы экранного доступа
access-reader-windows = Modivi работает с программами экранного доступа: NVDA, JAWS, Экранный диктор.
access-reader-mac = Modivi работает с программой экранного доступа VoiceOver.
access-reader-linux = Modivi работает с программой экранного доступа Orca.
access-reader-on = Сейчас работает программа экранного доступа.

## The welcome, shown once when the system has something of it on
access-welcome-lead = В системе включено:
# The tick under each thing the system has on.
access-welcome-use = Использовать в Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Использовать в Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = Уведомления видны дольше: { $n } { $n ->
        [one] секунду
        [few] секунды
       *[many] секунд
    }
    .text = Сообщения Modivi тоже будут видны дольше.
access-welcome-reader = Работает программа экранного доступа
access-welcome-later = Всё это можно поменять потом: «{ main-nav-more }» → «{ access-title }»
access-welcome-go = Продолжить
