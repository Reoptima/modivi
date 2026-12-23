# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = na dysku brakuje { $lack }.
copies-changed = świat się zmieniał, gdy go kopiowałem. Zamknij wszystko, co może go zmieniać, i spróbuj jeszcze raz.
copies-game-open = gra jest teraz otwarta i świat może się zmieniać. Zamknij grę i spróbuj jeszcze raz.
# Lines of the log. $world: the world's name.
copies-made = Świat „{ $world }” jest skopiowany
copies-back = Świat „{ $world }” wrócił z kopii
# $n: how many programs in the copy were left out.
copies-back-skipped = Świat „{ $world }” wrócił z kopii. Pominięte programy: { $n } — świat { $n ->
        [one] go
       *[other] ich
    } nie potrzebuje.
