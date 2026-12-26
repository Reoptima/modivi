no_window-title = Modivi no se abrió
no_window-text =
    Modivi no pudo abrir su ventana. Casi siempre es por la tarjeta gráfica: la ventana se dibuja con OpenGL, que viene con su controlador.

    1. Actualiza el controlador de la tarjeta gráfica (Intel, AMD o NVIDIA).
    2. Si te has conectado a este ordenador de forma remota o Modivi está en una máquina virtual, ábrelo directamente en el ordenador.

    Texto del error: { $error }

no_window-why = La ventana de Modivi se dibuja con OpenGL o, si no funciona, con Direct3D. Los dos vienen con el controlador de la tarjeta gráfica. Aquí no ha arrancado ninguno de los dos.
no_window-do-update = Actualiza el controlador de la tarjeta gráfica y reinicia el ordenador. El nuevo está en la web de { $maker } y, si es un portátil, también en la de su fabricante.
no_window-do-update-any = Actualiza el controlador de la tarjeta gráfica y reinicia el ordenador. El nuevo está en la web del fabricante de la tarjeta o del ordenador.
no_window-do-install = La tarjeta gráfica de { $maker } no tiene instalado su propio controlador: Windows dibuja con uno básico, y su OpenGL es demasiado antiguo. Instala el controlador desde la web de { $maker } y reinicia el ordenador.
no_window-do-broken = Windows dice que la tarjeta gráfica no funciona (código { $code }). El motivo está en el Administrador de dispositivos, en las propiedades de la tarjeta. Lo que más suele ayudar es volver a instalar su controlador y reiniciar el ordenador.
no_window-do-remote = Te has conectado a este ordenador de forma remota, y así OpenGL a menudo no funciona. Abre Modivi directamente en el ordenador.
no_window-do-machine = Modivi está en una máquina virtual ({ $machine }), y su tarjeta gráfica no ofrece el OpenGL necesario. Activa la aceleración 3D en los ajustes de la máquina o abre Modivi en un ordenador normal.
no_window-do-again = Ahora OpenGL responde. Abre Modivi otra vez. Si la ventana sigue sin aparecer, actualiza el controlador de la tarjeta gráfica.
no_window-card = Tarjeta gráfica: { $name }, controlador { $version } del { $day }/{ $month }/{ $year }
no_window-card-bare = Tarjeta gráfica: { $name }
no_window-error = Error de Windows: { $said } ({ $call }, { $code })
no_window-error-none = Windows no dio el motivo ({ $call })
no_window-error-old = OpenGL aquí: { $version }. Modivi necesita 2.0 o posterior.
no_window-error-other = Texto del error: { $error }
no_window-site = Abrir la web de { $maker }
no_window-copy = Copiar
no_window-copied = Texto copiado.
