worlds-place = { $count ->
        [1] le monde { $names }
       *[other] les mondes { $names }{ $rest ->
            [0] {""}
           *[other] {" "}et { $rest } { $rest ->
                [one] autre
               *[other] autres
            }
        }
    }
