# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = diskte { $lack } yer eksik.
copies-changed = ben kopyalarken dünya değişiyordu. Onu değiştirebilecek her şeyi kapat ve tekrar dene.
copies-game-open = oyun şu an açık ve dünya değişiyor olabilir. Oyunu kapat ve tekrar dene.
# Lines of the log. $world: the world's name.
copies-made = “{ $world }” dünyası kopyalandı
copies-back = “{ $world }” dünyası kopyadan geri geldi
# $n: how many programs in the copy were left out.
copies-back-skipped = “{ $world }” dünyası kopyadan geri geldi. Atlanan program: { $n } — dünyanın { $n ->
        [one] buna
       *[other] bunlara
    } ihtiyacı yok.
