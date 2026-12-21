# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Accessibilité
access-about = Comment Modivi affiche le texte, les couleurs et le mouvement. « { common-as-system } » suit les réglages de l'ordinateur.

## The choices of a part ({ common-as-system } comes first)
access-on = Activé
access-off = Désactivé
# «Меньше движения»: always less motion, or never.
access-always = Toujours
access-never = Jamais

## The parts of the section
access-contrast = Mode contraste élevé
    .text = Des couleurs nettes : le texte, les bords et les icônes se voient mieux.
# Under a part's choices, when the system has it on now.
access-contrast-system = Le contraste élevé est activé dans le système.
access-text = Taille du texte
    .text = Tout dans la fenêtre grandit : texte, boutons, icônes.
    .keys = Les touches la changent aussi : { $key } avec plus ou moins ; { $key } et 0 pour la taille du système.
# $n: the system's text size in per cent.
access-text-system = Le texte du système est plus grand que d'habitude : { $n } %.
access-calm = Réduire les animations
    .text = Les fenêtres et les listes apparaissent tout de suite, sans mouvements doux.
access-calm-system = Les effets d'animation sont désactivés dans le système.
access-calm-playful = Désactive aussi les animations ludiques de « { setup-title } ».
access-messages = Messages
    .text = En bas de la fenêtre, un message dit ce qui a été fait, avec le bouton « { windows-undo } ».
access-stay = Les messages ne disparaissent pas seuls
    .tip = Le message reste jusqu'à ce que tu appuies sur « { windows-toast-hide } ».
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Les afficher aussi longtemps que les notifications du système : { $n } { $n ->
        [one] seconde
       *[other] secondes
    }
access-reader = Lecteurs d'écran
access-reader-windows = Modivi fonctionne avec les lecteurs d'écran : NVDA, JAWS, Narrateur.
access-reader-mac = Modivi fonctionne avec le lecteur d'écran VoiceOver.
access-reader-linux = Modivi fonctionne avec le lecteur d'écran Orca.
access-reader-on = Un lecteur d'écran est en marche.

## The welcome, shown once when the system has something of it on
access-welcome-lead = Activé dans le système :
# The tick under each thing the system has on.
access-welcome-use = Utiliser dans Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Utiliser dans Modivi : { $what }
# $n: the system's text size in per cent.
access-welcome-text = Texte plus grand : { $n } %
# $n: seconds.
access-welcome-notices = Les notifications restent plus longtemps : { $n } { $n ->
        [one] seconde
       *[other] secondes
    }
    .text = Les messages de Modivi resteront aussi plus longtemps.
access-welcome-reader = Un lecteur d'écran est en marche
access-welcome-later = Tu pourras tout changer plus tard : « { main-nav-more } » → « { access-title } »
access-welcome-go = Continuer
