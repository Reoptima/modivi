# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Mods de velocidad, un renderizado que tu ordenador aguante y memoria para el juego.
speed-home = ¿El juego va lento? Te digo qué mods lo aceleran y qué cambiar.
    .button = Acelerar el juego

## The screen
speed-title = ¿El juego va lento?
speed-about = Qué ayuda a que el juego vaya más rápido: mods de velocidad, lo que le estorba, hasta dónde dibuja el mundo y cuánta memoria tiene.

speed-trouble = Lo que estorba
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine y { $with } no funcionan juntos: el juego puede no abrirse o ir aún más lento. Mejor quédate con { $with }.
    .button = Desactivar OptiFine
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } y { $second } hacen lo mismo y se estorban. Con uno basta.
    .button = Desactivar { $second }
# $name: the shader pack.
speed-shaders = Los shaders “{ $name }” están activados. Quedan bonitos, pero son lo más pesado para la tarjeta gráfica. Si el juego va lento, prueba sin ellos.
    .button = Desactivar shaders

speed-mods = Mods de velocidad
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Solo mods conocidos.
       *[other] Solo mods conocidos que usan millones de jugadores.
    } Comprobado en Modrinth: existen para { $game }.
speed-asking = Mirando en Modrinth qué hay para { $game }…
speed-no-loader = Los mods se instalan junto con un cargador de mods: Fabric, NeoForge u otro. Esta versión del juego no tiene ninguno.
speed-offline = No se pudo preguntar a Modrinth. Revisa la conexión a internet.
    .button = Intentar de nuevo
speed-all-set = Ya está todo lo importante para la velocidad.
# $names: the mods for speed that are here.
speed-already = Ya instalados: { $names }
speed-install = Instalar
    .tip = Lo descargo de Modrinth con todo lo que necesita. Se puede quitar en “{ history-title }”.
speed-turn-on = Activar
    .tip = Ya está aquí, solo que desactivado. Lo activo.
# $n: how many mods.
speed-install-all = Instalar todos: { $n }
    .tip = Los descargo de Modrinth con todo lo que necesitan. Un botón en “{ history-title }” lo deja todo como estaba.

# What each mod does.
speed-mod-sodium = Dibuja el mundo mucho más rápido. Suele dar más fotogramas por segundo que nada.
speed-mod-embeddium = Dibuja el mundo mucho más rápido. Es Sodium para Forge y NeoForge.
speed-mod-lithium = Acelera el propio mundo: criaturas, mecanismos, física. En el juego no cambia nada.
speed-mod-canary = Acelera el propio mundo: criaturas, mecanismos, física. Es Lithium para Forge.
speed-mod-ferritecore = El juego necesita menos memoria.
speed-mod-modernfix = El juego arranca más rápido y usa menos memoria.
speed-mod-immediatelyfast = Dibuja más rápido textos, iconos y objetos en pantalla y en los menús.
speed-mod-entityculling = No dibuja criaturas ni cofres que no se ven tras las paredes.
speed-mod-moreculling = No dibuja caras de bloques que igualmente no se ven, por ejemplo dentro de las hojas.
speed-mod-dynamicfps = Cuando el juego está minimizado o estás en otra ventana, casi no carga el ordenador.
speed-mod-badoptimizations = Quita trabajo innecesario con el cielo, la luz y los mapas en la mano.
speed-mod-c2me = Crea y carga más rápido las nuevas zonas del mundo.
speed-mod-scalablelux = Calcula la luz más rápido, así el mundo carga antes.
speed-mod-slipstream = Lleva más rápido a la pantalla del Mac los fotogramas ya dibujados.
speed-mod-gla = Da al juego OpenGL 4.6 en lugar del antiguo 4.1 de Apple: lo piden los shaders complejos y mods como Voxy. Parte de su código es cerrado: su autor no lo publica.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Renderizado
# $render, $sim: chunks now.
speed-distance-now = Ahora: renderizado { $render } { $render ->
        [one] chunk
       *[other] chunks
    }, simulación { $sim } { $sim ->
        [one] chunk
       *[other] chunks
    }
speed-distance-about = El renderizado es hasta dónde ves el mundo. La simulación es hasta dónde, a tu alrededor, el mundo vive: crecen las plantas, se mueven las criaturas. Cuanto menos, más fácil para el ordenador.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = El ordenador tiene { $gb } GB de memoria. Aguanta un renderizado de { $render } y una simulación de { $sim }.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] El renderizado ya es menor, y Modivi no lo aumenta.
       *[sim] La simulación ya es menor, y Modivi no la aumenta.
    }
speed-distance-ok = Justo lo que va bien con { $gb } GB de memoria.
speed-distance-set = Poner { $render } y { $sim }
    .tip = La niebla estará más cerca y el juego irá más rápido. Se puede deshacer en “{ history-title }”.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Cuando al juego le falta memoria, va a tirones o se cierra solo: entonces dale más. Si le basta, la que sobra no lo hará ir más rápido. { setup-memory-hint }
speed-no-file = El juego aún no tiene su archivo de opciones. Ábrelo una vez y aquí se podrá cambiar la distancia.
speed-next-start = El juego usará los cambios la próxima vez que se abra. Cualquiera se puede deshacer en “{ history-title }”.
