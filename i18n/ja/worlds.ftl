worlds-place = ワールド{ $names }{ $rest ->
        [0] {""}
       *[other] ほか{ $rest }個
    }
worlds-older = { $place }に「{ $name }」のものがあります。古いバージョンのModで入ると、そのバージョンにないものは永久になくなります。
