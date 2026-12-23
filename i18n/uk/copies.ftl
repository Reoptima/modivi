# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = на диску бракує { $lack }.
copies-changed = світ змінювався, поки я його копіював. Закрий усе, що може його змінювати, і спробуй знову.
copies-game-open = гра зараз відкрита, і світ може змінюватися. Закрий гру і спробуй знову.
# Lines of the log. $world: the world's name.
copies-made = Світ «{ $world }» скопійовано
copies-back = Світ «{ $world }» повернуто з копії
# $n: how many programs in the copy were left out.
copies-back-skipped = Світ «{ $world }» повернуто з копії. Пропущено програм: { $n } — світу { $n ->
        [1] вона не потрібна
       *[other] вони не потрібні
    }.
