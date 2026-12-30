worlds-place = { $count ->
        [1] { $names } dünyası
       *[other] { $names } dünyaları{ $rest ->
            [0] {""}
           *[other] {" "}ve { $rest } dünya daha
        }
    }
worlds-older = “{ $name }” modundan gelen şeyler şurada var: { $place }. Modun daha eski bir sürümüyle oraya girersen, o sürümde olmayanlar sonsuza dek kaybolur.
