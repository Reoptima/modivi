# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Accesibilidad
access-about = Cómo muestra Modivi el texto, los colores y el movimiento. “{ common-as-system }” sigue la configuración del ordenador.

## The choices of a part ({ common-as-system } comes first)
access-on = Sí
access-off = No
# «Меньше движения»: always less motion, or never.
access-always = Siempre
access-never = Nunca

## The parts of the section
access-contrast = Modo de alto contraste
    .text = Colores nítidos: el texto, los bordes y los iconos se ven mejor.
# Under a part's choices, when the system has it on now.
access-contrast-system = El alto contraste está activado en el sistema.
access-text = Tamaño del texto
    .text = Todo en la ventana se hace más grande: texto, botones, iconos.
    .keys = También con las teclas: { $key } con más o menos; { $key } y 0 vuelve al tamaño del sistema.
# $n: the system's text size in per cent.
access-text-system = El texto del sistema es más grande de lo normal: { $n } %.
access-calm = Reducir movimiento
    .text = Las ventanas y las listas aparecen al instante, sin movimientos suaves.
access-calm-system = Los efectos de animación están desactivados en el sistema.
access-calm-playful = También desactiva las animaciones divertidas de “{ setup-title }”.
access-messages = Mensajes
    .text = Abajo en la ventana aparece un mensaje con lo que se hizo y el botón “{ windows-undo }”.
access-stay = Los mensajes no desaparecen solos
    .tip = El mensaje se queda hasta que pulses “{ windows-toast-hide }”.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Mostrarlos tanto tiempo como las notificaciones del sistema: { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
access-reader = Lectores de pantalla
access-reader-windows = Modivi funciona con lectores de pantalla: NVDA, JAWS, Narrador.
access-reader-mac = Modivi funciona con el lector de pantalla VoiceOver.
access-reader-linux = Modivi funciona con el lector de pantalla Orca.
access-reader-on = Ahora hay un lector de pantalla en marcha.

## The welcome, shown once when the system has something of it on
access-welcome-lead = Activado en el sistema:
# The tick under each thing the system has on.
access-welcome-use = Usar en Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Usar en Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n } %
# $n: seconds.
access-welcome-notices = Las notificaciones duran más: { $n } { $n ->
        [one] segundo
       *[other] segundos
    }
    .text = Los mensajes de Modivi también durarán más.
access-welcome-reader = Hay un lector de pantalla en marcha
access-welcome-later = Todo esto se puede cambiar después: “{ main-nav-more }” → “{ access-title }”
access-welcome-go = Continuar
