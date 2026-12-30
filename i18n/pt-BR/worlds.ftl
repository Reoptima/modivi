worlds-place = { $count ->
        [1] no mundo { $names }
       *[other] nos mundos { $names }{ $rest ->
            [0] {""}
           *[other] {" "}e mais { $rest }
        }
    }
worlds-older = Há coisas de “{ $name }” { $place }. Se você entrar lá com uma versão mais antiga do mod, o que não existe nela vai sumir para sempre.
