no_window-title = Modivi ne s'est pas ouvert
no_window-text =
    Modivi n'a pas pu ouvrir sa fenêtre. Le plus souvent, cela vient de la carte graphique : la fenêtre est dessinée avec OpenGL, fourni par son pilote.

    1. Mets à jour le pilote de la carte graphique (Intel, AMD ou NVIDIA).
    2. Si tu es connecté à cet ordinateur à distance ou si Modivi tourne dans une machine virtuelle, ouvre-le directement sur l'ordinateur.

    Texte de l'erreur : { $error }

no_window-why = La fenêtre de Modivi est dessinée avec OpenGL ou, s'il ne marche pas, avec Direct3D. Tous deux sont fournis par le pilote de la carte graphique. Ici, aucun des deux n'a démarré.
no_window-do-update = Mets à jour le pilote de la carte graphique et redémarre l'ordinateur. Le nouveau pilote est sur le site de { $maker } et, pour un portable, aussi sur celui de son fabricant.
no_window-do-update-any = Mets à jour le pilote de la carte graphique et redémarre l'ordinateur. Le nouveau pilote est sur le site du fabricant de la carte ou de l'ordinateur.
no_window-do-install = La carte graphique { $maker } n'a pas son propre pilote : Windows dessine avec un pilote de base, dont l'OpenGL est trop ancien. Installe le pilote depuis le site de { $maker } et redémarre l'ordinateur.
no_window-do-broken = Windows signale que la carte graphique ne fonctionne pas (code { $code }). La raison est indiquée dans le Gestionnaire de périphériques, dans les propriétés de la carte. Le plus souvent, il suffit de réinstaller son pilote et de redémarrer l'ordinateur.
no_window-do-remote = Tu es connecté à cet ordinateur à distance, et OpenGL ne marche souvent pas ainsi. Ouvre Modivi directement sur l'ordinateur.
no_window-do-machine = Modivi tourne dans une machine virtuelle ({ $machine }), dont la carte graphique ne fournit pas l'OpenGL nécessaire. Active l'accélération 3D dans les réglages de la machine ou ouvre Modivi sur un ordinateur ordinaire.
no_window-do-again = OpenGL répond maintenant. Ouvre Modivi encore une fois. Si la fenêtre n'apparaît toujours pas, mets à jour le pilote de la carte graphique.
no_window-card = Carte graphique : { $name }, pilote { $version } du { $day }/{ $month }/{ $year }
no_window-card-bare = Carte graphique : { $name }
no_window-error = Erreur de Windows : { $said } ({ $call }, { $code })
no_window-error-none = Windows n'a pas donné de raison ({ $call })
no_window-error-old = OpenGL ici : { $version }. Modivi a besoin de la version 2.0 ou plus récente.
no_window-error-other = Texte de l'erreur : { $error }
no_window-site = Ouvrir le site de { $maker }
no_window-copy = Copier
no_window-copied = Texte copié.
