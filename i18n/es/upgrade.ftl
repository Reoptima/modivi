
upgrade-loading = Mirando qué versiones del juego han salido…

upgrade-error = No se pudo saber la lista de versiones: { $error }


upgrade-newest = Ya tienes la versión más nueva del juego ({ $version }): no hay nada que comprobar.

upgrade-target = Versión nueva:

upgrade-check = Comprobar

upgrade-snapshots = mostrar versiones de prueba

upgrade-snapshots-tip = Snapshots y prelanzamientos: salen antes de la versión de verdad

upgrade-ok = Ya puedes pasar a la { $version }

upgrade-ok-text = Para { $out } { $out ->
        [one] mod
       *[other] mods
    } ya hay versiones para la versión nueva{ $likely ->
        [0] {""}
        [one] , y uno más seguramente funcionará igual
       *[other] , y los otros { $likely } seguramente funcionarán igual
    }.

# In place of it when there are no mods.
upgrade-ok-none = En este juego no hay mods, así que no hay nada que comprobar.
upgrade-wait = No todos los mods están listos para Minecraft { $version }

upgrade-wait-text = Ya salieron { $out } de { $all }{ $likely ->
        [0] {""}
        [one] , y uno más seguramente funcionará igual
       *[other] , y otros { $likely } seguramente funcionarán igual
    }. { $wait } { $wait ->
        [one] mod todavía no funcionará
       *[other] mods todavía no funcionarán
    }: puedes esperar, o pasar sin { $wait ->
        [one] él y lo desactivaré
       *[other] ellos y los desactivaré
    }.

upgrade-go-title = Pasar a la { $version }

upgrade-go-about = Actualizaré lo que ya salió, desactivaré lo que allí no funcionará y cambiaré el launcher. Primero te lo mostraré y te preguntaré; puedes dejarlo como estaba con un botón.

upgrade-go-no-loader = Todavía no ha salido { $loader } para la { $version }: por ahora no se puede pasar.

# A game with no mod loader. $version: the new game version.
upgrade-go-plain = Con un solo botón Modivi solo cambia de versión los juegos con Fabric o Quilt, y este no tiene cargador de mods. Elige { $version } en el launcher y ya está.
upgrade-go-only-fabric-quilt = Con un solo botón solo sé pasar desde Fabric y Quilt.
# A version with a name of its own, made by hand. $loader: Fabric or Quilt.
upgrade-go-own = Parece que esta versión del juego se configuró a mano. No la cambio yo: se perdería lo que se le añadió. El instalador de { $loader } pone una versión nueva al lado en el launcher, y esta se queda.
upgrade-go-theirs = La versión de este juego la cambia { $launcher }, en los ajustes de la instalación. Después podrás actualizar aquí los mods para la versión nueva. Allí también se crea una nueva al lado.

upgrade-go-prism = La versión de esta instancia la cambia el propio { $launcher }. Pero Modivi puede instalar al lado una nueva, con la { $version } y tus mods.
upgrade-go-beside = { beside-way }…
upgrade-go = Pasar a la { $version }…

upgrade-bar-tip = Los verdes ya salieron, los azules seguramente funcionarán, los naranjas todavía no y los grises no se sabe

upgrade-library = biblioteca
upgrade-held = necesita { $library }, que aún no ha salido

upgrade-version = versión { $version }

upgrade-packs = Paquetes de recursos: salieron versiones nuevas para { $ok } de { $all } (los paquetes suelen funcionar también sin actualizar).

upgrade-shaders = Shaders: salieron versiones nuevas para { $ok } de { $all } (los paquetes suelen funcionar también sin actualizar).

upgrade-ready-out = ya salieron
    .sub = hay versiones para ella
    .about = Ya salieron: tienen versiones propias para la versión nueva

upgrade-ready-likely = seguramente
    .sub = funcionarán igual
    .about = Seguramente funcionarán: el autor no prohibió las versiones nuevas, pero no es seguro

upgrade-ready-not-yet = todavía no
    .sub = por ahora no funcionarán
    .about = Todavía no salieron: por ahora no funcionarán, hay que esperar versiones nuevas

upgrade-ready-unknown = se desconoce
    .sub = no está en Modrinth
    .about = Se desconoce: no están en Modrinth, míralo en la web del autor

upgrade-switch = ¿Pasar a Minecraft { $mc }?
    .ok = Pasar a { $mc }

upgrade-switch-test = Esta es una versión de prueba del juego: tiene errores y casi no salen mods para ella.

upgrade-switch-worlds = En { $place } hay cosas de mods que todavía no existen para { $mc }. No entres ahí en la versión nueva hasta que salgan esos mods; si no, sus cosas se perderán para siempre.

upgrade-switch-up = Actualizaré
    .card = actualizaré
    .short = hay versiones para ella
    .about = Descargaré de Modrinth las versiones hechas para { $mc }. Los archivos viejos irán a la copia de seguridad.

upgrade-switch-keep = Dejaré
    .card = dejaré
    .short = seguramente funcionarán
    .about = No toco estos mods: junto a cada uno dice por qué. Seguramente funcionarán así, pero no es seguro.

upgrade-switch-off = Desactivaré
    .card = desactivaré
    .short = por ahora no funcionarán
    .about = Todavía no tienen versiones nuevas y las viejas no funcionarán en el juego nuevo. Los archivos se quedan: los activarás cuando salgan. Si quitas la marca, el mod seguirá activado y el juego seguramente no arrancará con él.

upgrade-switch-kept = { $name } — { $why }
upgrade-switch-held = { $name } — necesita { $library }, que aún no ha salido
# Among the mods that get new versions: one that is not here yet. $names: the mods that need it.
upgrade-switch-add = { $name } { $version } — mod nuevo, sin él no funciona: { $names }
# $names: mods whose new files Modivi could not read to the end before the move.
upgrade-switch-unread = Comprobados solo en parte, no se pudo leer de antemano una parte del archivo: { $names }

upgrade-step-worlds =
    Copiaré
    los mundos
    .tip = Antes del cambio haré copias de los mundos marcados. Si falla aunque sea una, el cambio no empezará.
upgrade-step-loader =
    { $name } { $loader }
    para { $mc }
    .tip = Instalaré el cargador de mods para la versión nueva y cambiaré tu instalación del launcher a él. La memoria y los demás ajustes se quedan.

upgrade-step-mods =
    Actualizaré
    y desactivaré mods
    .tip = Descargaré las versiones nuevas solo de Modrinth y las comprobaré. No borro nada: los archivos viejos van a la copia de seguridad y los desactivados se quedan en la carpeta.

upgrade-step-play =
    “Jugar”:
    el launcher baja el juego
    .tip = El launcher descargará el juego { $mc } cuando pulses “Jugar”. Tardará unos minutos.

upgrade-step-undo =
    ¿Te arrepientes?
    “Deshacer”
    .tip = Todo vuelve con un botón en “{ history-title }”. Los mundos que ya abriste en la versión nueva vuelven desde las copias hechas antes del cambio.

upgrade-window-how = ASÍ SERÁ

upgrade-window-mods = QUÉ PASARÁ CON LOS MODS


upgrade-window-tick-all = { windows-tick-all }

upgrade-window-untick-all = { windows-untick-all }
