world_share-title = Un mundo con sus mods

world_share-about = Los mods de Modrinth van como enlaces: quien reciba el archivo los descarga solo. Los demás mods y el propio mundo van dentro del archivo.

world_share-none = Todavía no hay mundos: primero juega en “Un jugador”.

world_share-measuring = calculando tamaño…

world_share-mods = Los mods de este mundo y lo que necesitan: { $n }

world_share-mods-all = Todos tus mods activados: { $n }

world_share-unknown = Este mundo no recuerda con qué mods se jugó, así que pondré todos tus mods activados.

world_share-all = Poner también mis otros mods activados
    .tip = Minimapa, mods de rendimiento y demás: sin ellos se puede entrar al mundo, pero con ellos se juega como siempre.

world_share-lacking = En este mundo también se jugó con estos mods, pero ahora no los tienes o están desactivados, así que no irán en el archivo ({ $n }): { $names }.

world_share-running = Si este mundo está abierto ahora en el juego, sal al menú principal: el juego cambia todo el rato un mundo abierto.

world_share-save = Guardar en “Descargas”

world_share-saving = Guardando: { $done } de { $total }

world_share-saved = Listo: “{ $file }” está en “Descargas”.

world_share-send = Envía este archivo como cualquier otro: por chat o en un pendrive. Quien lo reciba lo elige en Modivi, en “{ sharing-take }”, o lo arrastra a la ventana. El mundo aparece en su “Un jugador”, y Modivi instala los mods cuando los marque.

world_share-show = Mostrar archivo

world_share-failed = No se pudo guardar el mundo: { $error }

world_share-open = { $os ->
    [windows] ahora está abierto en el juego. Sal al menú principal y vuelve a intentarlo.
   *[other] { copies-game-open }
}

world_share-gone = este mundo ya no está en la carpeta del juego.
world_share-link = en la carpeta del mundo hay un enlace a otro lugar: “{ $name }”. Un mundo así no se puede tomar entero.

world_share-file = Mundo { $world } { $time }

world_share-summary = El mundo “{ $world }” con sus mods. Hecho en Modivi

world_share-put = El mundo “{ $world }” está en su sitio

world_share-put-skipped = El mundo “{ $world }” está en su sitio. Programas omitidos: { $n }. El mundo no { $n ->
        [one] lo
       *[other] los
    } necesita.

world_share-odd = algo no va bien con el archivo del mundo, así que no lo instalaré
