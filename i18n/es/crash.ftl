crash-what-block = bloque
crash-what-mob = criatura
crash-what-item = objeto
crash-what-picture = imagen

crash-when = { $day } de { $month ->
        [1] enero
        [2] febrero
        [3] marzo
        [4] abril
        [5] mayo
        [6] junio
        [7] julio
        [8] agosto
        [9] septiembre
        [10] octubre
        [11] noviembre
       *[12] diciembre
    }, { $time }
crash-span-day = { $from }–{ $to }
crash-span-days = { $from } — { $to }

crash-pc-memory = Tu ordenador se quedó sin [memoria RAM](term-ram) y [Java](term-java) tuvo que detenerse. Antes de jugar, cierra el navegador y otros programas pesados.
crash-pc-memory-too-much = Tu ordenador se quedó sin [memoria RAM](term-ram) y [Java](term-java) tuvo que detenerse. Antes de jugar, cierra el navegador y otros programas pesados. Además, le diste demasiada memoria al juego: { $now } GB de los { $pc } GB de tu ordenador. Es mejor dejarle { $give } GB.
crash-memory-give = Al juego se le acabó la [memoria](term-game-memory): podía usar hasta { $now } GB. Dale { $give } GB: tu ordenador tiene { $pc } GB y los demás programas tendrán suficiente.
crash-memory-max = Al juego se le acabó la [memoria](term-game-memory) y no puedes darle más de { $now } GB: tu ordenador solo tiene { $pc } GB. Ayudará bajar la distancia de renderizado en las opciones del juego o usar menos mods.
crash-memory-launcher = Al juego se le acabó la [memoria](term-game-memory). Dale más: en el launcher de Minecraft abre “Instalaciones”, elige tu versión, pulsa “Más opciones” y en “[Argumentos de JVM](term-jvm-args)” sube el número que está después de -Xmx (-Xmx6G son 6 GB).
crash-memory-launcher-had = Al juego se le acabó la [memoria](term-game-memory) (tenía hasta { $mb } MB). Dale más: en el launcher de Minecraft abre “Instalaciones”, elige tu versión, pulsa “Más opciones” y en “[Argumentos de JVM](term-jvm-args)” sube el número que está después de -Xmx (-Xmx6G son 6 GB).
crash-memory-other = Al juego se le acabó la [memoria](term-game-memory). Dale más: abre en { $launcher } los ajustes de esta instancia y sube ahí la memoria.
crash-memory-other-had = Al juego se le acabó la [memoria](term-game-memory) (tenía hasta { $mb } MB). Dale más: abre en { $launcher } los ajustes de esta instancia y sube ahí la memoria.
crash-java-mod = “{ $name }” está hecho para una versión más nueva de Minecraft: necesita [Java](term-java) { $need } y el juego funciona con Java { $have }. Instala la versión de este mod que sea para tu juego.
crash-java-some = Algún mod está hecho para una versión más nueva de Minecraft: necesita [Java](term-java) { $need } y el juego funciona con Java { $have }. Instala mods que sean para tu versión del juego.
crash-java-newer = Algún mod está hecho para una versión de Minecraft más nueva que la tuya. Instala mods que sean para tu versión del juego.

crash-missing-in-game = { $who ->
        [named] “{ $name }”
       *[some] Algún mod
    } busca en el propio juego algo que no existe: está hecho para otra versión de Minecraft. Instala la versión de este mod que sea para tu juego.
crash-missing-in-mod = { $who ->
        [named] “{ $name }”
       *[some] Algún mod
    } busca en “{ $owner }” algo que no está ahí: sus versiones no encajan entre sí. Actualiza los dos, o vuelve a la versión anterior de “{ $owner }” si lo actualizaste hace poco.
crash-missing-mod = { $who ->
        [named] “{ $name }”
       *[some] Algún mod
    } busca una parte de otro mod ({ $part }) y no la encuentra. Seguramente falta otro mod: en la página del mod dice qué necesita.
crash-mixin = “{ $name }” no pudo meter su código en el juego. Pasa cuando el mod está hecho para otra versión de Minecraft o choca con otro mod. Actualízalo o desactívalo.
crash-loading = El mod “{ $name }” no se cargó y el juego se detuvo. Pasa cuando está hecho para otra versión de Minecraft o tiene un error. Actualízalo o desactívalo.
crash-disk-full = El disco se quedó sin espacio y el juego no pudo guardar un archivo. Libera espacio: en “{ space-title }” puedes ver qué ocupa más.
crash-gpu = El juego se ejecutó con la tarjeta gráfica más débil, “{ $used }”, aunque tu ordenador tiene una más potente: “{ $better }”. { $os ->
    [windows] Actívala para Minecraft: en la configuración de gráficos de Windows pulsa “{ $browse }”, { $java ->
            [found] elige el Java del juego (puedes copiar la ruta con el botón)
           *[unknown] elige el javaw.exe con el que se abre el juego
        } y pon “{ $high }”.
    [macos] Para que el juego use la más potente, desactiva el cambio automático de gráficos en la configuración de batería de macOS.
   *[other] Abre el juego con la más potente: muchos launchers tienen un ajuste para eso y, si no, ayuda la variable de entorno DRI_PRIME=1 (con una tarjeta NVIDIA, el comando prime-run).
}
crash-browse = Examinar
crash-high-performance = Alto rendimiento
crash-driver = Falló el controlador de la tarjeta gráfica, no el juego. Lo que más suele ayudar es instalar un controlador nuevo desde la web del fabricante de la tarjeta.
crash-driver-vendor = Falló el controlador de la tarjeta gráfica, no el juego. Lo que más suele ayudar es instalar un controlador nuevo desde la web de { $vendor }.
crash-maximum = { $rule } o anterior
crash-fabric-missing = En ese momento faltaba { $target } para { $owner }.
crash-fabric-conflict = { $owner } es incompatible con { $target }. La versión instalada era { $found }.
crash-fabric-version = { $owner } necesitaba { $target }. La versión instalada era { $found }.
crash-fabric-unknown = { $name } — sin versión activa confirmada
crash-fabric-now = Ahora en el juego · { $list }
crash-startup = El cargador de mods se negó a iniciar el juego: faltan algunos mods o no encajan entre sí. Mira en la página “Mi juego”: seguramente ya hay un botón que lo arregla.
crash-shaders-not-it = Los shaders no tienen la culpa: el juego se cerraba tanto con ellos como sin ellos.
crash-shaders-on = Durante el crasheo estaban activados los shaders { $names }.
crash-shaders-try = Durante el crasheo estaban activados los shaders { $names }. Prueba otro shader o juega sin shaders: si el crasheo desaparece, la culpa es de ellos.
crash-suspect-gone = “{ $name }” ya se quitó desde entonces. Si el crasheo no se repite, la culpa era suya.
crash-suspect-updated = “{ $name }” se actualizó desde entonces (antes { $then }, ahora { $now }): quizá ya arreglaron el error.
crash-suspect-off = Desactiva “{ $name }” y repite los mismos pasos en el juego. Vuelve a activar el mod y compara el resultado.
crash-suspect-several = En el informe no se ve cuál de estos mods tiene la culpa. Pruébalos de uno en uno, empezando por “{ $name }”: desactívalo, repite los mismos pasos en el juego y vuelve a activarlo. Si sin uno de los mods no hay crasheo, lo más probable es que la culpa sea suya.
crash-no-suspect = Según el informe no se ve qué mod tiene la culpa. Si el crasheo se repite, abre el informe y enséñaselo a quien reunió los mods o al autor del mod.
crash-only-engine = En el error solo aparecen mods por los que pasa casi todo, y ellos casi nunca tienen la culpa. Si el crasheo se repite, enséñale el informe al autor de uno de ellos.
crash-pack = También puedes desactivar un rato el paquete de recursos “{ $name }”: cambia justo lo que hizo fallar el juego.
