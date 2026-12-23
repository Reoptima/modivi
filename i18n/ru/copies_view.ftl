# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Этот мир лежит в папке другой игры. Выбери эту игру в Modivi, и здесь появятся его копии.

## A copy made now
copies_view-make = Скопировать мир сейчас
# "backups": the folder's own name, as it is.
copies_view-make-where = Копия — один файл в папке «backups»: туда же их складывает сама игра.
copies_view-make-game = Игра открыта. Закрой её, и можно будет копировать.
# $error: why, a small letter first.
copies_view-make-cannot = Скопировать не получится: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Займёт до { $need }, на диске свободно { $free }.
copies_view-make-need = Займёт до { $need }.
copies_view-make-go = Сделать копию
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Не хватает места: нужно { $need }, а на диске свободно { $free }. Освободи ещё { $lack }.

## While it goes. $got, $all: sizes
copies_view-waits = Начну, когда закончу другие дела
copies_view-paused = Работа на паузе
copies_view-paused-note = Начну, когда закроешь это окно и нажмёшь «{ queue-go-on }» наверху.
copies_view-starts = Начинаю…
copies_view-waits-game = Закрой игру — тогда начну
copies_view-copying = Копирую мир: { $got } из { $all }
copies_view-copying-note = Это окно можно закрыть: копия доделается сама. Игру пока не открывай, иначе копирование остановится.
copies_view-checking = Проверяю, что копия целая
copies_view-putting = Возвращаю мир: { $got } из { $all }
copies_view-putting-note = Это окно можно закрыть: мир вернётся сам. Игру пока не открывай, иначе он останется таким, как сейчас.

## The copies there are
copies_view-reading = Смотрю, какие есть копии…
# A number stands after it.
copies_view-list = Копии этого мира
copies_view-none = Пока ни одной. Копии, сделанные в самой игре, тоже появятся здесь.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Сегодня, { $time }
        [1] Вчера, { $time }
       *[other] { $when }
    }
copies_view-broken = Файл испорчен или записан не до конца: вернуть из него нельзя
copies_view-folder = Показать файл копии
# For a screen reader: which copy the button is of.
copies_view-folder-name = Показать файл копии: { $when }
copies_view-back = Вернуть…
copies_view-back-name = Вернуть мир из копии: { $when }
copies_view-drop = Удалить копию
copies_view-drop-name = Удалить копию: { $when }
copies_view-note = Удалить сразу несколько копий, в том числе других миров, можно в общем списке.
    .link = Открыть список

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Вернуть мир «{ $world }» из копии?
copies_view-ask-now = Сейчас
copies_view-ask-then = Станет
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Играли сегодня в { $time }
        [1] Играли вчера в { $time }
       *[other] Играли { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Как сегодня в { $time }
        [1] Как вчера в { $time }
       *[other] Как { $when }
    }
copies_view-ask-lost = Всё, что сделано в мире после { $when }, из него пропадёт: новые постройки, вещи, открытая земля.
copies_view-ask-same = Мир с тех пор не менялся: он и сейчас такой же, как в копии.
copies_view-ask-backup = Нынешний мир целиком уйдёт в бэкап. Передумаешь — верни его в «{ history-title }».
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = Мира нет в игре
copies_view-ask-appears = Мир снова появится в списке миров игры. Передумаешь — отмени возврат в «{ history-title }».
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = Копия из Minecraft { $mc }, а сейчас игра { $now }. Открывай этот мир в { $mc }: в более старой версии он откроется с потерями или не откроется совсем.
copies_view-ask-older = Копия из Minecraft { $mc }, а сейчас игра { $now }. Когда откроешь мир, игра переделает его под { $now }. Сама копия не изменится.
copies_view-ask-stays = Копия останется на месте, её можно взять ещё раз.
copies_view-ask-room = На диске нужно { $need }, свободно { $free }.
copies_view-ask-close = Перед этим закрой игру.
copies_view-ask-go = Вернуть мир
