worlds-place = { $count ->
        [1] der Welt { $names }
       *[other] den Welten { $names }{ $rest ->
            [0] {""}
           *[other] {" "}und { $rest } weiteren
        }
    }
