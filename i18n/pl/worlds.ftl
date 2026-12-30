worlds-place = { $count ->
        [1] świecie { $names }
       *[other] światach { $names }{ $rest ->
            [0] {""}
           *[other] {" "}i jeszcze { $rest }
        }
    }
worlds-older = W { $place } są rzeczy z „{ $name }”. Jeśli wejdziesz tam ze starszą wersją moda, to, czego w niej nie ma, zniknie na zawsze.
