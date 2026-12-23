# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Цей світ лежить у теці іншої гри. Обери цю гру в Modivi, і тут з’являться його копії.

## A copy made now
copies_view-make = Скопіювати світ зараз
# "backups": the folder's own name, as it is.
copies_view-make-where = Копія — один файл у теці «backups»: туди ж їх складає сама гра.
copies_view-make-game = Гра відкрита. Закрий її, і можна буде копіювати.
# $error: why, a small letter first.
copies_view-make-cannot = Скопіювати не вийде: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Займе до { $need }, на диску вільно { $free }.
copies_view-make-need = Займе до { $need }.
copies_view-make-go = Зробити копію
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Бракує місця: потрібно { $need }, а на диску вільно { $free }. Звільни ще { $lack }.

## While it goes. $got, $all: sizes
copies_view-waits = Почну, коли закінчу інші справи
copies_view-paused = Робота на паузі
copies_view-paused-note = Почну, коли закриєш це вікно й натиснеш «{ queue-go-on }» угорі.
copies_view-starts = Починаю…
copies_view-waits-game = Закрий гру — тоді почну
copies_view-copying = Копіюю світ: { $got } з { $all }
copies_view-copying-note = Це вікно можна закрити: копія доробиться сама. Гру поки не відкривай, інакше копіювання зупиниться.
copies_view-checking = Перевіряю, що копія ціла
copies_view-putting = Повертаю світ: { $got } з { $all }
copies_view-putting-note = Це вікно можна закрити: світ повернеться сам. Гру поки не відкривай, інакше він залишиться таким, як зараз.

## The copies there are
copies_view-reading = Дивлюся, які є копії…
# A number stands after it.
copies_view-list = Копії цього світу
copies_view-none = Поки жодної. Копії, зроблені в самій грі, теж з’являться тут.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Сьогодні, { $time }
        [1] Учора, { $time }
       *[other] { $when }
    }
copies_view-broken = Файл пошкоджений або записаний не до кінця: повернути з нього не можна
copies_view-folder = Показати файл копії
# For a screen reader: which copy the button is of.
copies_view-folder-name = Показати файл копії: { $when }
copies_view-back = Повернути…
copies_view-back-name = Повернути світ із копії: { $when }
copies_view-note = Modivi копії сам не видаляє. Зайву можна видалити в її теці: її відкриє значок праворуч.

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Повернути світ «{ $world }» із копії?
copies_view-ask-now = Зараз
copies_view-ask-then = Стане
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Грали сьогодні о { $time }
        [1] Грали вчора о { $time }
       *[other] Грали { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Як сьогодні о { $time }
        [1] Як учора о { $time }
       *[other] Як { $when }
    }
copies_view-ask-lost = Усе, що зроблено у світі після { $when }, з нього пропаде: нові будівлі, речі, відкрита земля.
copies_view-ask-same = Світ відтоді не змінювався: він і зараз такий самий, як у копії.
copies_view-ask-backup = Нинішній світ цілком ляже в резервну копію Modivi. Передумаєш — поверни його в «{ history-title }».
copies_view-ask-stays = Копія залишиться на місці, її можна взяти ще раз.
copies_view-ask-room = На диску потрібно { $need }, вільно { $free }.
copies_view-ask-close = Перед цим закрий гру.
copies_view-ask-go = Повернути світ
