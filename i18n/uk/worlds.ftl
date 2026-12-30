worlds-place = { $count ->
        [1] світі { $names }
       *[other] світах { $names }{ $rest ->
            [0] {""}
           *[other] {" "}та ще { $rest }
        }
    }
worlds-older = У { $place } є речі з «{ $name }». Якщо зайти туди зі старою версією мода, те, чого в ній немає, зникне назавжди.
