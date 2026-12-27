# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Bilan du monde
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to } { $year }
       *[no] { $from } { $since } – { $to } { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = progrès { $mods ->
        [yes] dans le jeu et les mods
       *[no] dans le jeu
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Minutes dans le monde
           *[hours] Heures dans le monde
        }
        [way] Distance parcourue
        [foot] À pied
        [swum] À la nage
        [elytra] En élytres
        [horse] À cheval
        [boat] En bateau
        [rail] En wagonnet
        [mined] Blocs minés
        [diamonds] Minerais de diamant minés
        [mobs] Créatures vaincues
        [deaths] Morts
        [jumps] Sauts
        [bred] Animaux élevés
        [fish] Poissons pêchés
        [trades] Échanges avec les villageois
       *[slept] Nuits dans un lit
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] { $n ->
                [one] minute dans le monde
               *[other] minutes dans le monde
            }
           *[hours] { $n ->
                [one] heure dans le monde
               *[other] heures dans le monde
            }
        }
        [way] { $unit ->
            [km] km parcourus
           *[m] m parcourus
        }
        [foot] { $unit ->
            [km] km à pied
           *[m] m à pied
        }
        [swum] { $unit ->
            [km] km à la nage
           *[m] m à la nage
        }
        [elytra] { $unit ->
            [km] km en élytres
           *[m] m en élytres
        }
        [horse] { $unit ->
            [km] km à cheval
           *[m] m à cheval
        }
        [boat] { $unit ->
            [km] km en bateau
           *[m] m en bateau
        }
        [rail] { $unit ->
            [km] km en wagonnet
           *[m] m en wagonnet
        }
        [mined] { $n ->
            [one] bloc miné
           *[other] blocs minés
        }
        [diamonds] { $n ->
            [one] minerai de diamant miné
           *[other] minerais de diamant minés
        }
        [mobs] { $n ->
            [one] créature vaincue
           *[other] créatures vaincues
        }
        [deaths] { $n ->
            [one] mort
           *[other] morts
        }
        [jumps] { $n ->
            [one] saut
           *[other] sauts
        }
        [bred] { $n ->
            [one] animal élevé
           *[other] animaux élevés
        }
        [fish] { $n ->
            [one] poisson pêché
           *[other] poissons pêchés
        }
        [trades] { $n ->
            [one] échange avec les villageois
           *[other] échanges avec les villageois
        }
       *[slept] { $n ->
            [one] nuit dans un lit
           *[other] nuits dans un lit
        }
    }

## The window: what is on the picture

recap-numbers = Chiffres
recap-numbers-none = Le jeu n'a encore rien compté pour ce joueur. Les chiffres apparaîtront après les premières minutes dans le monde.
recap-feats-none = Ce joueur n'a pas encore de progrès.
# Over the list. $most: no more find room on the picture.
recap-picked = { $n } sur { $most } choisis
recap-picked-all = { $most } sur { $most } choisis, il n'y a plus de place
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Fond
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Maison
        [start] Point d'apparition
        [loved] Endroit préféré
        [last] Dernier endroit
       *[map] Carte
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] près de ton lit
           *[no] près du lit du joueur
        }
        [start] là où le monde commence
        [last] { $you ->
            [yes] là où tu as quitté le monde
           *[no] là où le joueur a quitté le monde
        }
        [map-home] vue de haut, autour de la maison
       *[map] vue de haut
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] là où tu as passé le plus de temps
       *[no] là où on a passé le plus de temps
    }
recap-own = Choisir une vue…
recap-own-about = ouvrir le monde et la trouver
recap-shot = Capture d'écran…
recap-shot-about = prise dans le jeu (F2)
# The same place from another side.
recap-other = Autre angle
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Lever du soleil
        [day] Jour
        [dusk] Coucher du soleil
       *[night] Nuit
    }
# For a screen reader: the button above.
recap-hour-is = Moment de la journée : { $hour }
recap-looking = Recherche d'une belle vue…
recap-drawing = Dessin de la vue…
recap-no-3d = La carte graphique ne peut pas dessiner ce monde en 3D : le fond peut être la carte ou une capture d'écran.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Cette capture n'a pas pu être ouverte : { $error }
recap-shot-kind = ce n'est pas une image PNG ou JPG
recap-shot-big = l'image est trop grande
# The title of the system's window that picks a file.
recap-shot-pick = Capture d'écran

## Finding a view oneself, in the world's 3D map

recap-own-hint = Trouve une vue qui te plaît. Sur l'image, il y aura ce qui est dans le cadre.
recap-own-take = Prendre cette vue
recap-own-leave = Revenir sans la prendre

## Done with it

recap-copy = Copier
recap-copied = L'image est copiée : tu peux la coller dans un chat.
recap-save = Enregistrer l'image
# $file: the picture's name.
recap-saved = L'image est dans « Téléchargements » : { $file }
recap-save-failed = L'image n'a pas pu être enregistrée : { $error }
recap-show = Montrer dans le dossier
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Image. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Bilan du monde
