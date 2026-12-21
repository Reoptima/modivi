worlds-place = { $count ->
        [1] { $names } dünyası
       *[other] { $names } dünyaları{ $rest ->
            [0] {""}
           *[other] {" "}ve { $rest } dünya daha
        }
    }
