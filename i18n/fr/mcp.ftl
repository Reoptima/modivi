mcp-title = Applis d'IA
mcp-about = Claude, ChatGPT ou une autre IA de cet ordinateur pourra travailler avec tes mods par l'intermédiaire de Modivi. Modivi n'a pas d'IA à lui.
mcp-tools = Autoriser l'IA à interroger Modivi
    .hint = Elle verra les mods, les problèmes, les plantages, les réglages et les noms des mondes.
mcp-deeds = Elle peut modifier le jeu
    .hint = Installer, mettre à jour et désactiver des mods, changer des réglages. Elle te montrera d'abord un plan.
mcp-alone = Le faire tout de suite, sans le bouton « { mcp-plan-yes } »
    .hint = L'IA décide seule. Tu peux tout annuler dans « { history-title } ».
mcp-private = Les réponses de Modivi vont à l'IA que tu connectes.
    .hint = Modivi en retire ton nom d'utilisateur, ton pseudo, les dossiers, les adresses des serveurs et le chat.
mcp-past = Les cases concernent ce que l'IA fait en passant par Modivi.
    .hint = Si elle a son propre accès aux fichiers de l'ordinateur, elle peut aussi modifier le jeu sans Modivi. Modivi ne pourra pas annuler ces changements.
mcp-connect-open = Connecter…
mcp-history = Ce que l'IA a changé
mcp-moved = Modivi est maintenant ailleurs et l'IA ne le trouvera pas. Connecte-la de nouveau.
mcp-connect = Connecter une IA
mcp-connect-needs = Il faut une application sur cet ordinateur : depuis le navigateur ou le téléphone, ça ne marchera pas.
mcp-connect-place = L'IA lancera Modivi depuis son emplacement actuel, et ce dossier risque d'être vidé un jour. Déplace d'abord Modivi vers un endroit permanent.
mcp-connect-drag = Modivi est ouvert depuis un emplacement temporaire, et l'IA ne l'y trouvera plus ensuite. Fais glisser Modivi dans le dossier « Applications » et ouvre-le de là.
mcp-claude = Claude
mcp-claude-about = Claude ouvrira la page de Modivi : clique dessus sur « Installer ». Il affiche l'avertissement rouge pour toute extension qui vient d'un fichier.
mcp-claude-connect = Connecter à Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT ouvrira la page de Modivi : clique dessus sur « Connecter ». Codex sera connecté en même temps.
mcp-chatgpt-again = Si Modivi y est déjà, retire-le d'abord, puis connecte-le : sinon, ChatGPT continuera à lancer Modivi depuis l'ancien emplacement.
mcp-chatgpt-connect = Connecter à ChatGPT
mcp-connect-shown = La page de Modivi est ouverte dans { $app }.
mcp-connect-none = L'application { $app } est introuvable sur cet ordinateur.
mcp-connect-failed = Impossible d'ouvrir la page de Modivi dans { $app }.
mcp-other = Une autre application
mcp-other-about = N'importe laquelle qui sait connecter des programmes par MCP : LM Studio, Claude Code.
mcp-other-copy = Copier le réglage
mcp-other-copied = Copié. Colle-le dans les réglages de l'application.
mcp-connect-then = Écris ensuite à l'IA avec des mots simples, par exemple : « Regarde avec Modivi pourquoi mon jeu plante et répare-le ».
mcp-connect-age = Chaque IA a ses propres règles d'âge
mcp-page = Ton Minecraft: Java Edition : mods, plantages et réglages. Ne change quelque chose que si tu l'autorises dans Modivi.
mcp-page-short = Mods, plantages et réglages de ton Minecraft: Java Edition
mcp-alone-ask = Laisser l'IA décider seule ?
mcp-alone-does = Elle installera, mettra à jour et désactivera des mods et changera des réglages tout de suite, sans demander. Les mods viennent uniquement de Modrinth, et les anciens fichiers restent dans les copies.
mcp-alone-risk = Une IA peut se tromper ou croire ce que quelqu'un a écrit sur la page d'un mod. Elle ne pourra ni supprimer pour toujours ni modifier les mondes, et un mod nouveau et peu connu attendra quand même ton clic.
mcp-alone-yes = Autoriser
mcp-plan = { $n ->
        [one] L'IA propose { $n } changement
       *[other] L'IA propose { $n } changements
    }
mcp-plan-reads = L'IA propose des changements
mcp-plan-reading = Je vérifie ce que ça va donner…
mcp-plan-back = L'IA demande de remettre comme avant
mcp-plan-from = { $app } · { $ago } · jeu { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = IA
mcp-plan-words = Ses mots, Modivi ne les a pas vérifiés :
mcp-plan-changed = Les fichiers du jeu ont changé entre-temps, le plan a donc été recalculé. Regarde-le encore une fois.
mcp-plan-yes = Appliquer
mcp-plan-no = Refuser
mcp-do = { $act ->
        [update] Mettre à jour { $name }
        [older] Revenir à la version précédente de { $name }
        [add] Installer { $name }
        [on] Activer { $name }
        [off] Désactiver { $name }
        [remove] Retirer { $name }
       *[copy] Copier le monde « { $name } »
    }
mcp-do-settings = Réglage du mod « { $name } »
mcp-do-options = Réglage du jeu
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name } : { $from } → { $to }
mcp-how-modrinth = { $versions } · depuis Modrinth
mcp-how-worlds = Dans { $place }, il y a des blocs ou des objets de ce mod : { $lost ->
        [off] sans lui, ils disparaîtront
       *[older] avec l'ancienne version, une partie disparaîtra
    }. { $copy ->
        [made] { $n ->
            [1] Modivi copiera d'abord ce monde.
           *[other] Modivi copiera d'abord ces mondes.
        }
       *[there] { $n ->
            [1] Il existe déjà une copie de ce monde.
           *[other] Il existe déjà des copies de ces mondes.
        }
    }
mcp-wait-copy = Impossible de copier le monde « { $world } » : { $why }
mcp-wait-room = Il manque { $lack } pour les copies des mondes.
mcp-wait-unread = Le fichier de « { $name } » { $version } n'a pas pu être lu : on ne sait donc pas s'il va avec les autres mods.
mcp-wait-new = « { $name } » est un mod nouveau et peu connu : { $loads ->
        [one] { $loads } téléchargement
       *[other] { $loads } téléchargements
    }, sur Modrinth depuis { $days ->
        [one] { $days } jour
       *[other] { $days } jours
    }.
mcp-task = { $n ->
        [one] Plan de l'IA : { $n } changement
       *[other] Plan de l'IA : { $n } changements
    }
mcp-task-back = Annuler ce que l'IA a changé
mcp-failed = Le plan de l'IA n'a pas abouti, rien n'a été changé
mcp-failed-back = Impossible d'annuler les changements de l'IA
mcp-did = { $n ->
        [one] L'IA a fait { $n } changement
       *[other] L'IA a fait { $n } changements
    }
mcp-did-words = { $ago } · ses mots : « { $why } »
mcp-did-copied = { $n ->
        [1] Monde copié : { $names }
       *[other] Mondes copiés : { $names }
    }
mcp-did-fine = Modivi a vérifié le jeu ensuite : aucun problème.
mcp-did-seen = Compris
mcp-did-undo = Remettre comme avant
mcp-did-more = et { $n } de plus
