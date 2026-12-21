worlds-place = { $count ->
        [1] no mundo { $names }
       *[other] nos mundos { $names }{ $rest ->
            [0] {""}
           *[other] {" "}e mais { $rest }
        }
    }
