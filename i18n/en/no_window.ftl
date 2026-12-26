no_window-title = Modivi didn't open
no_window-text =
    Modivi couldn't open its window. Most often it is the graphics card: OpenGL draws the window, and the card's driver provides it.

    1. Update the graphics driver (Intel, AMD or NVIDIA).
    2. If you are connected to this computer remotely, or Modivi runs in a virtual machine, open it on the computer itself.

    The error: { $error }

no_window-why = OpenGL draws Modivi's window, or Direct3D if OpenGL does not work. The graphics driver provides both. Here neither of them started.
no_window-do-update = Update the graphics driver and restart the computer. The new driver is on { $maker }'s website, and for a laptop also on the website of its maker.
no_window-do-update-any = Update the graphics driver and restart the computer. The new driver is on the website of whoever made the graphics card or the computer.
no_window-do-install = The { $maker } graphics card has no driver of its own installed: Windows draws with a basic one, and its OpenGL is too old. Install the driver from { $maker }'s website and restart the computer.
no_window-do-broken = Windows says the graphics card is not working (code { $code }). The reason is in Device Manager, in the card's properties. What usually helps is installing its driver again and restarting the computer.
no_window-do-remote = You are connected to this computer remotely, and OpenGL often does not work that way. Open Modivi on the computer itself.
no_window-do-machine = Modivi is running in a { $machine } virtual machine, whose graphics card does not provide the OpenGL it needs. Turn on 3D acceleration in the machine's settings, or open Modivi on a regular computer.
no_window-do-again = OpenGL is answering now. Open Modivi again. If the window still does not appear, update the graphics driver.
no_window-card = Graphics card: { $name }, driver { $version } of { $year }-{ $month }-{ $day }
no_window-card-bare = Graphics card: { $name }
no_window-error = Windows error: { $said } ({ $call }, { $code })
no_window-error-none = Windows gave no reason ({ $call })
no_window-error-old = OpenGL here: { $version }. Modivi needs 2.0 or later.
no_window-error-other = The error: { $error }
no_window-site = Open { $maker }'s website
no_window-copy = Copy
no_window-copied = Text copied.
