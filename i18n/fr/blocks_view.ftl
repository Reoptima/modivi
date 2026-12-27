blocks_view-found = { $more ->
        [0] { $name }
        [one] { $name } et { $more } autre
       *[other] { $name } et { $more } autres
    } : { $blocks_shown } { $blocks ->
        [one] bloc
       *[other] blocs
    } dans { $places_shown } { $places ->
        [one] chunk
       *[other] chunks
    }

blocks_view-not-yet = { $more ->
        [0] { $name }
        [one] { $name } et { $more } autre
       *[other] { $name } et { $more } autres
    } : rien pour l'instant

blocks_view-nowhere = { $more ->
        [0] { $name }
        [one] { $name } et { $more } autre
       *[other] { $name } et { $more } autres
    } : aucun dans cette dimension
blocks_view-none-read = { $more ->
        [0] { $name }
        [one] { $name } et { $more } autre
       *[other] { $name } et { $more } autres
    } : aucun dans la partie lue

blocks_view-reading = { $n } % lu
    .game = { $n } % lu. Le jeu est ouvert : je lis plus lentement pour ne pas le gêner
    .server = { $n } % lu. Le serveur est démarré : je lis plus lentement pour ne pas le gêner

blocks_view-stopped = Arrêté à { $n } %

blocks_view-more = sur la carte, les { $n } premiers

blocks_view-dot = { $name } : { $shown } { $n ->
        [one] bloc
       *[other] blocs
    }, hauteur de { $from } à { $to }
    .one = { $name } : hauteur { $from }

blocks_view-place = x { $x }, z { $z }, hauteur { $from }
    .span = x { $x }, z { $z }, hauteur { $from }–{ $to }
blocks_view-dot-of = { $shown } { $n ->
        [one] bloc
       *[other] blocs
    }, hauteur de { $from } à { $to }
    .one = hauteur { $from }
