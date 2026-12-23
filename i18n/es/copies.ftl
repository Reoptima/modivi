# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = en el disco faltan { $lack }.
copies-changed = el mundo cambiaba mientras lo copiaba. Cierra todo lo que pueda cambiarlo y vuelve a intentarlo.
copies-game-open = el juego está abierto ahora y el mundo puede estar cambiando. Cierra el juego y vuelve a intentarlo.
# Lines of the log. $world: the world's name.
copies-made = El mundo “{ $world }” está copiado
copies-back = El mundo “{ $world }” ha vuelto desde la copia
# $n: how many programs in the copy were left out.
copies-back-skipped = El mundo “{ $world }” ha vuelto desde la copia. Programas omitidos: { $n }. El mundo no { $n ->
        [one] lo
       *[other] los
    } necesita.
