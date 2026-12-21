worlds-place = { $count ->
        [1] the world { $names }
       *[other] the worlds { $names }{ $rest ->
            [0] {""}
           *[other] {" "}and { $rest } more
        }
    }
