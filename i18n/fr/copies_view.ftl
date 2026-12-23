# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Ce monde est dans le dossier d'un autre jeu. Choisis ce jeu dans Modivi, et ses copies apparaîtront ici.

## A copy made now
copies_view-make = Copier le monde maintenant
# "backups": the folder's own name, as it is.
copies_view-make-where = Une copie, c'est un seul fichier dans le dossier « backups » : le jeu lui-même y range aussi les siennes.
copies_view-make-game = Le jeu est ouvert. Ferme-le, et tu pourras copier le monde.
# $error: why, a small letter first.
copies_view-make-cannot = Impossible de le copier : { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = Prendra jusqu'à { $need }, il y a { $free } de libre sur le disque.
copies_view-make-need = Prendra jusqu'à { $need }.
copies_view-make-go = Faire une copie
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Pas assez de place : il faut { $need }, et il y a { $free } de libre sur le disque. Libère encore { $lack }.

## While it goes. $got, $all: sizes
copies_view-waits = Je commencerai quand j'aurai fini les autres tâches
copies_view-paused = Le travail est en pause
copies_view-paused-note = Je commencerai quand tu fermeras cette fenêtre et cliqueras sur « { queue-go-on } » en haut.
copies_view-starts = Je commence…
copies_view-waits-game = Ferme le jeu et je commence
copies_view-copying = Copie du monde : { $got } sur { $all }
copies_view-copying-note = Tu peux fermer cette fenêtre : la copie se terminera toute seule. N'ouvre pas encore le jeu, sinon la copie s'arrêtera.
copies_view-checking = Je vérifie que la copie est entière
copies_view-putting = Je remets le monde : { $got } sur { $all }
copies_view-putting-note = Tu peux fermer cette fenêtre : le monde reviendra tout seul. N'ouvre pas encore le jeu, sinon le monde restera comme il est maintenant.

## The copies there are
copies_view-reading = Je regarde quelles copies existent…
# A number stands after it.
copies_view-list = Copies de ce monde
copies_view-none = Aucune pour l'instant. Les copies faites dans le jeu lui-même apparaîtront ici aussi.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Aujourd'hui, { $time }
        [1] Hier, { $time }
       *[other] { $when }
    }
copies_view-broken = Le fichier est abîmé ou n'a pas été écrit jusqu'au bout : impossible de remettre le monde à partir de lui
copies_view-folder = Montrer le fichier de la copie
# For a screen reader: which copy the button is of.
copies_view-folder-name = Montrer le fichier de la copie : { $when }
copies_view-back = Remettre…
copies_view-back-name = Remettre le monde à partir de la copie : { $when }
copies_view-drop = Supprimer la copie
copies_view-drop-name = Supprimer la copie : { $when }
copies_view-note = Pour supprimer plusieurs copies à la fois, y compris d'autres mondes, utilise la liste commune.
    .link = Ouvrir la liste

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = Remettre le monde « { $world } » à partir de la copie ?
copies_view-ask-now = Maintenant
copies_view-ask-then = Après
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Joué aujourd'hui à { $time }
        [1] Joué hier à { $time }
       *[other] Joué le { $when }
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Comme aujourd'hui à { $time }
        [1] Comme hier à { $time }
       *[other] Comme le { $when }
    }
copies_view-ask-lost = Tout ce qui a été fait dans le monde après le { $when } en disparaîtra : nouvelles constructions, objets, terres explorées.
copies_view-ask-same = Le monde n'a pas changé depuis : il est le même que dans la copie.
copies_view-ask-backup = Le monde actuel va en entier dans la sauvegarde. Si tu changes d'avis, récupère-le dans « { history-title } ».
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = Le monde n'est pas dans le jeu
copies_view-ask-appears = Le monde réapparaîtra dans la liste des mondes du jeu. Si tu changes d'avis, annule cela dans « { history-title } ».
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = La copie vient de Minecraft { $mc }, et le jeu est maintenant en { $now }. Ouvre ce monde dans { $mc } : une version plus ancienne l'ouvrira avec des pertes ou pas du tout.
copies_view-ask-older = La copie vient de Minecraft { $mc }, et le jeu est maintenant en { $now }. Quand tu ouvriras le monde, le jeu le convertira pour { $now }. La copie elle-même ne changera pas.
copies_view-ask-stays = La copie reste à sa place et peut resservir.
copies_view-ask-room = Il faut { $need } sur le disque, il y a { $free } de libre.
copies_view-ask-close = Avant cela, ferme le jeu.
copies_view-ask-go = Remettre le monde
