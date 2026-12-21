worlds-place = { $count ->
        [1] świecie { $names }
       *[other] światach { $names }{ $rest ->
            [0] {""}
           *[other] {" "}i jeszcze { $rest }
        }
    }
