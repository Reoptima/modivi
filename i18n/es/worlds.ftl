worlds-place = { $count ->
        [1] el mundo { $names }
       *[other] los mundos { $names }{ $rest ->
            [0] {""}
           *[other] {" "}y { $rest } más
        }
    }
