worlds-place = { $count ->
        [1] 世界{ $names }
       *[other] { $count } 个世界（{ $names }{ $rest ->
            [0] {""}
           *[other] 等
        }）
    }
