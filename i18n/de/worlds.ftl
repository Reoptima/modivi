worlds-place = { $count ->
        [1] der Welt { $names }
       *[other] den Welten { $names }{ $rest ->
            [0] {""}
           *[other] {" "}und { $rest } weiteren
        }
    }
worlds-older = In { $place } gibt es Dinge aus „{ $name }“. Wenn du mit einer älteren Version des Mods dort hineingehst, verschwindet für immer, was es in ihr nicht gibt.
