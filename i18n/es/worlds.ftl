worlds-place = { $count ->
        [1] el mundo { $names }
       *[other] los mundos { $names }{ $rest ->
            [0] {""}
           *[other] {" "}y { $rest } más
        }
    }
worlds-older = En { $place } hay cosas de “{ $name }”. Si entras ahí con una versión anterior del mod, lo que ella no tiene se perderá para siempre.
