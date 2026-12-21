worlds-place = { $count ->
        [1] { $names } 세계
       *[other] { $names }{ $rest ->
            [0] {""}
           *[other] {" "}등
        } 세계 { $count }개
    }
