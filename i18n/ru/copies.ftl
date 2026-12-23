# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = на диске не хватает { $lack }.
copies-changed = мир менялся, пока я его копировал. Закрой всё, что может его менять, и попробуй снова.
copies-game-open = игра сейчас открыта, и мир может меняться. Закрой игру и попробуй снова.
# Lines of the log. $world: the world's name.
copies-made = Мир «{ $world }» скопирован
copies-back = Мир «{ $world }» возвращён из копии
# $n: how many programs in the copy were left out.
copies-back-skipped = Мир «{ $world }» возвращён из копии. Пропущено программ: { $n } — миру { $n ->
        [1] она не нужна
       *[other] они не нужны
    }.
