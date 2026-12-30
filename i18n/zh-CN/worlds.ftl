worlds-place = { $count ->
        [1] 世界{ $names }
       *[other] { $count } 个世界（{ $names }{ $rest ->
            [0] {""}
           *[other] 等
        }）
    }
worlds-older = { $place }里有“{ $name }”的东西。如果用旧版本的模组进入那里，旧版本没有的东西会永久消失。
