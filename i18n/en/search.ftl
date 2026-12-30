# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = Search
    .tip = Find anything: a page, a mod or one of its settings ({ $keys })
search-hint = What are you looking for? A page, a mod or a setting
search-start = For example: “lag”, “Sodium”, “fog” or “undo”.
search-nothing = Nothing found. Try another word — or search Modrinth.
search-reading = Reading the mods' settings…
search-layout = Looks like another keyboard layout was on. Searching for “{ $query }”.
search-group-places = Pages and actions
search-group-items = Installed
search-more = { $n } more — show
search-modrinth = Search Modrinth for “{ $query }”
    .sub = New mods for your game
search-keys-pick = choose
search-keys-open = open
search-keys-close = close
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] Resource pack
    [shader] Shader
    [datapack] Data pack
    [plugin] Plugin
    [library] Library
   *[mod] Mod
}
search-off = off
search-on-value = on
search-off-value = off

## Where each place is in the window: under its name

search-spot-menu = Menu
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = My game: ready to play?
    .words = main start check problems errors fix everything ready worlds can I play
search-go-mods = My mods
    .words = modpack list installed turn on turn off remove delete libraries helpers
search-go-updates = Updates
    .words = update all new versions outdated latest { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = Turned off mods
    .words = disabled switched off not working
search-go-packs = { pages-tab-packs }
    .words = resourcepacks textures texture packs pictures sounds
search-go-shaders = { pages-tab-shaders }
    .words = shaderpacks shadows lighting graphics pretty Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = datapacks worlds
search-go-catalog = { main-nav-catalog }
    .words = new mods catalog download install add browse Modrinth resource packs shaders
search-go-crashes = { main-nav-crashes }
    .words = crashing crash closes won't start error broken
search-go-more = { main-nav-more }
    .words = other everything else menu
search-go-upgrade = { pages-tab-upgrade }
    .words = update the game upgrade version Minecraft move to
search-go-speed = { speed-title }
    .words = lag laggy stutter fps slow faster speed up performance optimize render distance Sodium Lithium memory RAM
search-go-keys = { keys-title }
    .words = controls keybinds key bindings buttons conflict same key two actions rebind shortcuts
search-go-server = { more-server }
    .words = server multiplayer join connect can I join server mods
search-go-own-server = { own_server-title }
    .words = own server my server server folder server.properties eula server mods sync synchronize Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = give send save modpack pack file mrpack picture Wi-Fi export mod list
search-go-take = Take someone's modpack
    .words = get receive import open modpack pack file mrpack picture Wi-Fi friend
search-go-world = { world_share-title }
    .words = share world send world save world map friend
search-go-history = { history-title }
    .words = history undo revert go back restore backup what changed
search-go-cleaning = { space-title }
    .words = disk space free up clean delete old backups logs reports cache
search-go-access = { access-title }
    .words = accessibility large text font small hard to see contrast high contrast narrator screen reader NVDA animation motion notifications messages
search-go-settings = Modivi settings
    .words = program options preferences beta versions
search-go-memory = { setup-memory-title }
    .words = RAM gigabytes out of memory allocate
search-go-language = Language
    .words = window language translation English Russian
search-go-update = Modivi version and updates
    .words = update Modivi check for updates version number which version beta new
search-go-playful = { setup-playful }
    .words = animations animation motion fun lively springy sparkles ticks turn off animations
search-go-festive = { setup-festive }
    .words = festive holiday new year winter snow christmas remove snow turn off snow
search-go-card = { setup-card-title }
    .words = graphics card gpu video card nvidia geforce rtx intel amd radeon 3d smoother battery
search-go-parts = { setup-parts }
    .words = download downloads slow freezes stuck hangs breaks off not downloading in parts
search-go-folder = { more-folder }
    .words = open folder .minecraft explorer files
search-go-tune = { settings-all-title }
    .words = configs config options mod options shader settings
search-go-tour = { setup-tour-title }
    .words = help how to use tips tutorial where is
search-go-play = Play
    .words = start the game launch launcher run
search-go-check = Check again
    .words = recheck rescan refresh check mods
search-go-quiz = { quiz-title }
    .words = questionnaire quiz pick choose what to install start playing with mods starter set Fabric NeoForge loader mods for friends shaders map
search-go-tips = { tour-tips }
    .words = tips hints tutorial groups more world map
search-go-news = { tour-news }
    .words = what's new article features pictures version about
search-go-support = { support-title }
    .words = support help star github link tell others donate sponsor ko-fi kofi patreon idea suggest feedback
search-go-game = Choose a game
    .words = game version installation launcher Prism Modrinth App CurseForge ATLauncher instance

search-go-ai = { mcp-title }
    .words = AI artificial intelligence claude chatgpt codex mcp connector connect
search-go-wait = { setup-wait-title }
    .words = wait waiting seconds timer countdown delete right away button don't wait

search-at-tip = Type @ and a mod's name to search only in it.
search-no-mod = No installed mod is called “{ $name }”.
search-mod-nothing = Nothing found in this mod. Try another word.
