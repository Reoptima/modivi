worlds-place = { $count ->
        [1] the world { $names }
       *[other] the worlds { $names }{ $rest ->
            [0] {""}
           *[other] {" "}and { $rest } more
        }
    }
worlds-older = There are things from “{ $name }” in { $place }. If you go in there with an older version of the mod, whatever that version does not have will be gone for good.
