worlds-place = { $count ->
        [1] { $names } 세계
       *[other] { $names }{ $rest ->
            [0] {""}
           *[other] {" "}등
        } 세계 { $count }개
    }
worlds-older = { $place }에 ‘{ $name }’의 것들이 있어요. 이전 버전의 모드로 들어가면 그 버전에 없는 것은 영영 사라져요.
