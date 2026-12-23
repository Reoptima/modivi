# Texts of src/world/copies.rs: copies of a world, and putting a world back from one.

# Shown after "Не получилось …: ", so a small letter first. $lack: how much is lacking ("4,1 ГБ").
copies-no-room = auf der Festplatte fehlen { $lack }.
copies-changed = die Welt hat sich geändert, während ich sie kopiert habe. Schließe alles, was sie ändern kann, und versuch es noch mal.
copies-game-open = das Spiel ist gerade offen, und die Welt kann sich ändern. Schließe das Spiel und versuch es noch mal.
# Lines of the log. $world: the world's name.
copies-made = Die Welt „{ $world }“ ist kopiert
copies-back = Die Welt „{ $world }“ ist aus der Kopie zurück
# $n: how many programs in the copy were left out.
copies-back-skipped = Die Welt „{ $world }“ ist aus der Kopie zurück. Übersprungene Programme: { $n } – die Welt braucht { $n ->
        [one] es
       *[other] sie
    } nicht.
