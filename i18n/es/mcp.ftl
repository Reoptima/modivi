mcp-title = Apps de IA
mcp-about = Claude, ChatGPT u otra IA de este ordenador podrá trabajar con tus mods a través de Modivi. Modivi no tiene una IA propia.
mcp-tools = Permitir que la IA pregunte a Modivi
    .hint = Verá los mods, los problemas, los crasheos, los ajustes y los nombres de los mundos.
mcp-deeds = Puede cambiar el juego
    .hint = Instalar, actualizar y desactivar mods, cambiar ajustes. Antes te enseñará un plan.
mcp-alone = Hacerlo al momento, sin el botón “{ mcp-plan-yes }”
    .hint = La IA decide sola. Puedes dejarlo como estaba en “{ history-title }”.
mcp-private = Las respuestas de Modivi van a la IA que conectes.
    .hint = Modivi quita de ellas tu nombre de usuario, tu nick, las carpetas, las direcciones de los servidores y el chat.
mcp-past = Las casillas valen para lo que la IA hace a través de Modivi.
    .hint = Si tiene acceso propio a los archivos del ordenador, también puede cambiar el juego sin Modivi. Modivi no podrá deshacer esos cambios.
mcp-connect-open = Conectar…
mcp-history = Qué cambió la IA
mcp-moved = Modivi está ahora en otro lugar y la IA no lo encontrará. Conéctala de nuevo.
mcp-connect = Conectar una IA
mcp-connect-needs = Hace falta una app en este ordenador: desde el navegador o el móvil no funcionará.
mcp-connect-place = La IA abrirá Modivi desde donde está ahora, y esa carpeta podría vaciarse. Mueve primero Modivi a un lugar permanente.
mcp-connect-drag = Modivi está abierto desde un lugar temporal, y después la IA no lo encontrará ahí. Arrastra Modivi a la carpeta «Aplicaciones» y ábrelo desde allí.
mcp-claude = Claude
mcp-claude-about = Claude abrirá la página de Modivi: pulsa allí “Instalar”. El aviso rojo lo muestra con cualquier extensión que viene de un archivo.
mcp-claude-connect = Conectar con Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT abrirá la página de Modivi: pulsa allí “Conectar”. Codex se conectará a la vez.
mcp-chatgpt-again = Si Modivi ya está allí, quítalo primero y luego conéctalo: si no, ChatGPT seguirá abriendo Modivi desde el lugar anterior.
mcp-chatgpt-connect = Conectar con ChatGPT
mcp-connect-shown = La página de Modivi está abierta en { $app }.
mcp-connect-none = No se encontró la app { $app } en este ordenador.
mcp-connect-failed = No se pudo abrir la página de Modivi en { $app }.
mcp-other = Otra app
mcp-other-about = Cualquiera que pueda conectar programas por MCP: LM Studio, Claude Code.
mcp-other-copy = Copiar el ajuste
mcp-other-copied = Copiado. Pégalo en los ajustes de la app.
mcp-connect-then = Después escribe a la IA con palabras normales, por ejemplo: “Mira con Modivi por qué crashea el juego y arréglalo”.
mcp-connect-age = Cada IA tiene sus propias normas de edad
mcp-page = Tu Minecraft: Java Edition: mods, crasheos y ajustes. Solo cambia algo si lo permites en Modivi.
mcp-page-short = Mods, crasheos y ajustes de tu Minecraft: Java Edition
mcp-alone-ask = ¿Dejar que la IA decida sola?
mcp-alone-does = Instalará, actualizará y desactivará mods y cambiará ajustes al momento, sin preguntar. Los mods vienen solo de Modrinth y los archivos antiguos se quedan en las copias.
mcp-alone-risk = Una IA puede equivocarse o creer lo que alguien escribió en la página de un mod. No podrá borrar nada para siempre ni cambiar los mundos, y un mod nuevo y poco conocido esperará igualmente a que pulses el botón.
mcp-alone-yes = Permitir
mcp-plan = { $n ->
        [one] La IA propone { $n } cambio
       *[other] La IA propone { $n } cambios
    }
mcp-plan-reads = La IA propone cambios
mcp-plan-reading = Comprobando qué pasará…
mcp-plan-back = La IA pide dejarlo como estaba
mcp-plan-from = { $app } · { $ago } · juego { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = IA
mcp-plan-words = Sus palabras, Modivi no las ha comprobado:
mcp-plan-changed = Los archivos del juego han cambiado mientras tanto, así que el plan se ha calculado de nuevo. Míralo otra vez.
mcp-plan-yes = Aplicar
mcp-plan-no = Rechazar
mcp-do = { $act ->
        [update] Actualizar { $name }
        [older] Volver a la versión anterior de { $name }
        [add] Instalar { $name }
        [on] Activar { $name }
        [off] Desactivar { $name }
        [remove] Quitar { $name }
       *[copy] Copiar el mundo “{ $name }”
    }
mcp-do-settings = Ajuste del mod “{ $name }”
mcp-do-options = Ajuste del juego
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · de Modrinth
mcp-how-worlds = En { $place } hay bloques u objetos suyos: { $lost ->
        [off] sin él desaparecerán
       *[older] con la versión anterior desaparecerá una parte
    }. { $copy ->
        [made] { $n ->
            [1] Modivi copiará antes este mundo.
           *[other] Modivi copiará antes estos mundos.
        }
       *[there] { $n ->
            [1] Ya hay una copia de este mundo.
           *[other] Ya hay copias de estos mundos.
        }
    }
mcp-wait-copy = No se puede copiar el mundo “{ $world }”: { $why }
mcp-wait-room = Para las copias de los mundos faltan { $lack }.
mcp-wait-unread = No se pudo leer el archivo de “{ $name }” { $version }, así que no se sabe si encaja con los demás mods.
mcp-wait-new = “{ $name }” es un mod nuevo y poco conocido: { $loads ->
        [one] { $loads } descarga
       *[other] { $loads } descargas
    }, { $days ->
        [one] { $days } día
       *[other] { $days } días
    } en Modrinth.
mcp-task = { $n ->
        [one] Plan de la IA: { $n } cambio
       *[other] Plan de la IA: { $n } cambios
    }
mcp-task-back = Dejar como estaba lo que cambió la IA
mcp-failed = El plan de la IA no salió bien, no se ha cambiado nada
mcp-failed-back = No se pudieron deshacer los cambios de la IA
mcp-did = { $n ->
        [one] La IA hizo { $n } cambio
       *[other] La IA hizo { $n } cambios
    }
mcp-did-words = { $ago } · sus palabras: “{ $why }”
mcp-did-copied = { $n ->
        [1] Mundo copiado: { $names }
       *[other] Mundos copiados: { $names }
    }
mcp-did-fine = Modivi comprobó el juego después: no hay problemas.
mcp-did-seen = Entendido
mcp-did-undo = Dejar como estaba
mcp-did-more = y { $n } más
