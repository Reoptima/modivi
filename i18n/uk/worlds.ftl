worlds-place = { $count ->
        [1] світі { $names }
       *[other] світах { $names }{ $rest ->
            [0] {""}
           *[other] {" "}та ще { $rest }
        }
    }
