mcp-title = AI apps
mcp-about = Claude, ChatGPT or another AI app on this computer will be able to work with your mods through Modivi. Modivi has no AI of its own.
mcp-tools = Let AI apps ask Modivi
    .hint = They will see your mods, problems, crashes, settings and the names of your worlds.
mcp-deeds = They may change the game
    .hint = Install, update and turn off mods, change settings. They show you a plan first.
mcp-alone = Do it at once, without the “{ mcp-plan-yes }” button
    .hint = The AI app decides by itself. You can undo it in “{ history-title }”.
mcp-private = Modivi's answers go to the AI app you connect.
    .hint = Modivi leaves out your user name, your nickname, folders, server addresses and the chat.
mcp-past = The ticks are for what an AI app does through Modivi.
    .hint = If it can get at the files on this computer by itself, it can change the game without Modivi too. Modivi can't undo such changes.
mcp-connect-open = Connect…
mcp-history = What AI apps changed
mcp-moved = Modivi is in another place now, and the AI app won't find it. Connect it again.
mcp-connect = Connect an AI app
mcp-connect-needs = You need an app on this computer: it won't work from a browser or a phone.
mcp-connect-place = The AI app will start Modivi from where it is now, and that folder may be cleaned up. Move Modivi to a permanent place first.
mcp-connect-drag = Modivi is running from a temporary place, and the AI app won't find it there later. Drag Modivi to the Applications folder and open it from there.
mcp-claude = Claude
mcp-claude-about = Claude will open the Modivi page: click “Install” there. It shows the red warning for every extension that comes from a file.
mcp-claude-connect = Connect to Claude
mcp-chatgpt = ChatGPT
mcp-chatgpt-about = ChatGPT will open the Modivi page: click “Connect” there. Codex will be connected along with it.
mcp-chatgpt-again = If Modivi is already there, remove it first and then connect: otherwise ChatGPT keeps starting Modivi from the old place.
mcp-chatgpt-connect = Connect to ChatGPT
mcp-connect-shown = The Modivi page is open in { $app }.
mcp-connect-none = The { $app } app was not found on this computer.
mcp-connect-failed = Couldn't open the Modivi page in { $app }.
mcp-other = Another app
mcp-other-about = Any app that can connect programs over MCP: LM Studio, Claude Code.
mcp-other-copy = Copy the setting
mcp-other-copied = Copied. Paste it into the app's settings.
mcp-connect-then = Then write to the AI app in plain words, for example: “Use Modivi to find out why my game crashes, and fix it”.
mcp-connect-age = Each AI app has its own age rules
mcp-page = Your Minecraft: Java Edition: mods, crashes and settings. Changes something only if you allow it in Modivi.
mcp-page-short = Mods, crashes and settings of your Minecraft: Java Edition
mcp-alone-ask = Let the AI app decide by itself?
mcp-alone-does = It will install, update and turn off mods and change settings at once, without asking. Mods come only from Modrinth, and the old files stay in copies.
mcp-alone-risk = An AI app can make mistakes or believe what a stranger wrote on a mod's page. It cannot delete anything for good or change worlds, and a new, little-known mod will still wait for your click.
mcp-alone-yes = Allow
mcp-plan = { $n ->
        [one] The AI app suggests { $n } change
       *[other] The AI app suggests { $n } changes
    }
mcp-plan-reads = The AI app suggests changes
mcp-plan-reading = Checking what will come of it…
mcp-plan-back = The AI app asks to undo its change
mcp-plan-from = { $app } · { $ago } · game { $game }
mcp-plan-from-reads = { $app } · { $ago }
mcp-app = AI app
mcp-plan-words = Its own words; Modivi has not checked them:
mcp-plan-changed = The game's files have changed since, so the plan was worked out again. Please look at it once more.
mcp-plan-yes = Apply
mcp-plan-no = Decline
mcp-do = { $act ->
        [update] Update { $name }
        [older] Go back to the earlier version of { $name }
        [add] Install { $name }
        [on] Turn on { $name }
        [off] Turn off { $name }
        [remove] Remove { $name }
       *[copy] Copy the world “{ $name }”
    }
mcp-do-settings = Setting of the mod “{ $name }”
mcp-do-options = Game setting
mcp-how-versions = { $from } → { $to }
mcp-how-setting = { $name }: { $from } → { $to }
mcp-how-modrinth = { $versions } · from Modrinth
mcp-how-worlds = There are blocks or items from it in { $place }: { $lost ->
        [off] without the mod they will be gone
       *[older] with the older version some of them will be gone
    }. { $copy ->
        [made] { $n ->
            [1] Modivi will copy this world first.
           *[other] Modivi will copy these worlds first.
        }
       *[there] { $n ->
            [1] There is already a copy of this world.
           *[other] There are already copies of these worlds.
        }
    }
mcp-wait-copy = The world “{ $world }” can't be copied: { $why }
mcp-wait-room = There is not enough space for copies of the worlds: { $lack } more is needed.
mcp-wait-unread = The file of “{ $name }” { $version } could not be read, so nobody knows whether it fits the other mods.
mcp-wait-new = “{ $name }” is a new and little-known mod: { $loads ->
        [one] { $loads } download
       *[other] { $loads } downloads
    }, on Modrinth for { $days ->
        [one] { $days } day
       *[other] { $days } days
    }.
mcp-task = { $n ->
        [one] The AI app's plan: { $n } change
       *[other] The AI app's plan: { $n } changes
    }
mcp-task-back = Undo what the AI app changed
mcp-failed = The AI app's plan did not work out; nothing was changed
mcp-failed-back = Couldn't undo what the AI app changed
mcp-did = { $n ->
        [one] The AI app made { $n } change
       *[other] The AI app made { $n } changes
    }
mcp-did-words = { $ago } · its words: “{ $why }”
mcp-did-copied = { $n ->
        [1] World copied: { $names }
       *[other] Worlds copied: { $names }
    }
mcp-did-fine = Modivi checked the game after that: no problems.
mcp-did-seen = Got it
mcp-did-undo = Put it back as it was
mcp-did-more = and { $n } more
