# Texts of src/launcher/quiz.rs and quiz_view.rs. The notes are in the Russian file.

quiz-title = Pick mods
quiz-about = A couple of questions, and Modivi picks mods for the way you play. It installs only what isn't there yet.
quiz-step = Step { $n } of 2: { $name }
quiz-step-loader = Loader
quiz-step-wishes = What you want in the game
quiz-next = Next

quiz-loader-question = Which mod loader should be installed?
quiz-loader-about = The loader is what runs mods. Each mod is made for its loader, so the choice decides which mods you can install.
quiz-mod-first = “{ $name }” needs a mod loader, and this game doesn't have one yet. Install the loader here, then go back to “{ main-nav-catalog }” for the mod.
quiz-recommended = Recommended
quiz-count = Mods for Minecraft { $mc } on Modrinth: { $count }.
quiz-count-most = The most mods for Minecraft { $mc } on Modrinth: { $count }.
quiz-site = { $site } website
quiz-fabric-first = Usually the first to come out for new game versions: on their release day or earlier.
quiz-fabric-modivi = Modivi installs it by itself, together with Fabric API, and removes it the same way, as one entry in “{ history-title }”.
quiz-fabric-guide = How to install it and where to find mods
quiz-neoforge-old = NeoForge has the most mods for Minecraft 1.21.1: { $count }.
quiz-neoforge-big = Many big mods about technology and magic are made for it and for Forge: Create, Mekanism, Applied Energistics 2. They usually come out later for new game versions.
quiz-neoforge-how = It's installed with its own installer from the NeoForge website. Once it's in, Modivi notices it and comes back to these questions.
quiz-quilt = A fork of Fabric: it runs most Fabric mods, and mods take Fabric API from it. The loader has been in beta since 2022; Quilt closed its own library, QSL, in December 2025. Modivi installs it by itself.
quiz-forge = The loader NeoForge split off from in 2023. Needed mostly for older modpacks. It's installed with its own installer from its website.
quiz-forge-old = Forge has the most mods for Minecraft 1.20.1: { $count }.
quiz-more-loaders = Two more loaders: Quilt and Forge
quiz-no-numbers = How many mods each one has can't be found out right now: Modrinth didn't answer.
quiz-loader-bar = Loader: { $loader }

quiz-with = Will you play with others?
    .hint = If only in singleplayer, tick nothing.
quiz-host = My world for friends
    .text = In the game this is the “Open to LAN” button: friends join over Wi-Fi nearby or over the internet.
quiz-server = On a server
    .text = A server from “Multiplayer”. Some mods work there only if the server has them too.
quiz-what = What should be added?
    .hint = You can pick several.
quiz-faster = Faster
    .text = More frames, a smoother game.
quiz-prettier = Prettier
    .text = Shaders: light, shadows, water and sky.
quiz-handier = Handier
    .text = A map, recipes, hints, the inventory.
quiz-new = New things in the game
    .text = Mobs, blocks, adventures. Your worlds will start to depend on these mods.

quiz-list = What I'll install
quiz-group = { $wish }: { $n } of { $all } — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }: { $n } of { $all }
quiz-group-none = { $wish }: nothing to install
quiz-looking = Looking at what's out for Minecraft { $mc }…
quiz-looking-new = Looking for the game version that fits and what's out for it…
quiz-other-game = There's no { $loader } with Fabric API for Minecraft { $shown }, so I'll install it for Minecraft { $mc }.
quiz-failed = Couldn't ask Modrinth: { $error }
quiz-is-off = Already here, but switched off — I'll switch it on
quiz-taken = Already here: { $name }
quiz-refused = Doesn't get along with “{ $name }”
quiz-not-out = Not out for { $mc } yet
quiz-unasked = Couldn't find out from Modrinth
quiz-needs-shaders = Needs Iris: without it the shader won't show
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = What { $name } is: its description and pictures
quiz-none-out = The mods of this set aren't out for { $loader } { $mc } yet.
quiz-speed-page = What else you can do: “{ speed-title }”
quiz-already = Already here: { $names }
quiz-who-host = only you
    .tip = Friends don't need to install it: they join without this mod.
quiz-who-all = needed by everyone
    .tip = Works only when everyone playing together has it, and the server too.
quiz-server-about = Mods for speed, maps and recipes are let in on any server. Mods with new blocks must be the same ones the server has — the server check shows which.
quiz-new-about = There are thousands of such mods, and it's better to choose them yourself. “{ main-nav-catalog }” has the sections “{ ui-category-adventure }”, “{ ui-category-mobs }”, “{ ui-category-worldgen }” and “{ ui-category-decoration }”.
quiz-new-find = Open “{ main-nav-catalog }”
quiz-api = And Fabric API, the base that nearly every Fabric mod needs.
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = Base
quiz-api-row = Nearly every Fabric mod needs it: many won't start without it.
quiz-nothing-asked = Tick what you want in the game.

quiz-mod-iris = Shows shaders and works together with Sodium.
quiz-mod-oculus = Shows shaders in a game with Forge.
quiz-mod-complementary = A shader: soft light, shadows, water and clouds. It's switched on right away; you can switch it off in the “{ pages-tab-shaders }” list.
quiz-mod-lights = A torch in your hand lights up the area, not only a placed one.
quiz-mod-minimap = A small map in the corner of the screen.
quiz-mod-worldmap = A big map of everything you've explored.
quiz-mod-jei = Recipes for every item: what is crafted from what.
quiz-mod-jade = A hint at the top of the screen: what block or creature is in front of you.
quiz-mod-appleskin = Shows how filling food is.
quiz-mod-mousetweaks = Move items around the inventory faster, with the mouse and the wheel.
quiz-mod-zoomify = Zoom in like a spyglass, on one key.
quiz-mod-e4mc = Gives your world an address friends use to join over the internet, without setting up the router. The connection goes through the mod author's servers.
quiz-mod-voice = Voice with the people playing in your world. Works in a world opened to LAN over Wi-Fi nearby; voice doesn't go through e4mc. Not ticked by itself: tick it if you want to talk by voice.
quiz-server-jei = On a server, recipes show only if JEI is installed there too.
quiz-server-minimap = Some servers don't allow showing other players and mobs on the map.

quiz-bar-first = First install { $loader }
quiz-by-hand = Download the installer from the { $loader } website, open it, choose { common-install-client } and confirm. The installer is a .jar file; if it doesn't open, this computer has no Java, and then it's easier to choose Fabric. Once the loader is in, Modivi notices it and opens this list.
quiz-pick-fabric = Choose Fabric

quiz-bar = { $n ->
        [one] { $n } mod
       *[other] { $n } mods
    } for { $loader } and Minecraft { $mc }
quiz-install = Install { $n } { $n ->
        [one] mod
       *[other] mods
    }
    .tip = Everything goes in as one entry in “{ history-title }”, and comes back out the same way.
quiz-bar-none = Everything ticked is already here
quiz-see-list = See the list

quiz-after = After installing
    .catalog = Find more mods
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = The mods of these sets add no new blocks or items, so your worlds don't depend on them: any of them can be switched off later. And if you don't like something, everything goes back in “{ history-title }”.
quiz-ask-check = If these mods are installed, the game may not start

quiz-other-no-loader = This instance has no mod loader. { $launcher } installs it: in this instance's settings, or in a new instance with Fabric. Once the loader is there, come back here and Modivi will pick mods.
quiz-has-loader = Loader: { $loader } { $version }, Minecraft { $mc }.
quiz-loader-there = { $launcher } changes the loader, in the instance's settings.

quiz-offer = Pick more mods?
    .text = A couple of questions, and Modivi suggests mods for speed, looks, convenience and playing with friends. It installs only what isn't there yet.
    .later = Not now
    .never = Don't ask again

quiz-ask-new = Start playing with mods?
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Install { $n } { $n ->
        [one] mod
       *[other] mods
    }?
quiz-ok = Install
quiz-ask-what = Modivi will install { $loader } { $version } for Minecraft { $mc } and add the installation “{ $name }” to the launcher. The launcher will select it by itself.
quiz-ask-download = The launcher downloads the game { $mc } itself when you press “{ starter-play }” in it, so the first start takes longer than usual.
quiz-ask-close = Close the Minecraft Launcher before this: an open launcher won't see the new installation.
quiz-ask-open = The Minecraft Launcher is open right now. Close it, then press “{ quiz-ok }”.
quiz-mod-menu = A “Mods” button in the game's menu, with all your mods and their settings.
