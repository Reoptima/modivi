# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Accessibility
access-about = How Modivi shows text, colors and motion. “{ common-as-system }” follows the computer's own settings.

## The choices of a part ({ common-as-system } comes first)
access-on = On
access-off = Off
# «Меньше движения»: always less motion, or never.
access-always = Always
access-never = Never

## The parts of the section
access-contrast = High contrast mode
    .text = Clear colors: text, edges and icons are easier to see.
# Under a part's choices, when the system has it on now.
access-contrast-system = High contrast is on in the system now.
access-text = Text size
    .text = Everything in the window gets bigger: text, buttons, icons.
    .keys = The keys change it too: { $key } with plus or minus; { $key } with 0 goes back to the system's size.
# $n: the system's text size in per cent.
access-text-system = The system's text is bigger than usual: { $n }%.
access-calm = Reduce motion
    .text = Windows and lists appear at once, without smooth movement.
access-calm-system = Animation effects are off in the system now.
access-calm-playful = Also turns off the playful animations from “{ setup-title }”.
access-messages = Messages
    .text = A message at the bottom of the window says what was done, with an “{ windows-undo }” button.
access-stay = Messages stay until closed
    .tip = A message stays until you press “{ windows-toast-hide }”.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Show them as long as the system's notifications: { $n } { $n ->
        [one] second
       *[other] seconds
    }
access-reader = Screen readers
access-reader-windows = Modivi works with screen readers: NVDA, JAWS, Narrator.
access-reader-mac = Modivi works with the VoiceOver screen reader.
access-reader-linux = Modivi works with the Orca screen reader.
access-reader-on = A screen reader is running now.

## The welcome, shown once when the system has something of it on
access-welcome-lead = On in the system:
# The tick under each thing the system has on.
access-welcome-use = Use in Modivi
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Use in Modivi: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: { $n }%
# $n: seconds.
access-welcome-notices = Notifications stay longer: { $n } { $n ->
        [one] second
       *[other] seconds
    }
    .text = Modivi's messages will stay longer too.
access-welcome-reader = A screen reader is running
access-welcome-later = You can change all of this later: “{ main-nav-more }” → “{ access-title }”
access-welcome-go = Continue
