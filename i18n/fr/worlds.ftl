worlds-place = { $count ->
        [1] le monde { $names }
       *[other] les mondes { $names }{ $rest ->
            [0] {""}
           *[other] {" "}et { $rest } { $rest ->
                [one] autre
               *[other] autres
            }
        }
    }
worlds-older = Dans { $place }, il y a des choses de « { $name } ». Si tu y entres avec une version plus ancienne du mod, ce qu'elle ne connaît pas disparaîtra pour toujours.
