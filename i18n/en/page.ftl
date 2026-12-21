
page-downloads = { $count } { $n ->
        [one] download
       *[other] downloads
    }

page-news-loading = Loading what's new…

page-news-error = Couldn't load what changed: { $error }

page-news-none = The author didn't write what changed.

page-news-empty = No description.

page-news-more = And { $n } more earlier { $n ->
        [one] version
       *[other] versions
    }. You can find them on the mod's page on Modrinth.

page-author = by { $name }

page-remove-tip = The file goes to the backup, and you can put it back in “{ history-title }”

page-versions-tip = Install a different version, for example go back to the previous one
page-versions-new-tip = Pick a version before installing
page-variant-gone = { $version } is out, but it has no “{ $variant }” variant, so this one won't update by itself
    .pick = Pick a variant

page-settings = Settings

page-on = On · version { $version }

page-off = Off · version { $version }

page-on-bare = On

page-off-bare = Off

page-newer = A new version is out: { $version }
page-fits = Fits { $game }
page-fits-not = No version for your game: { $game }

page-not-on-modrinth = This file isn't on Modrinth, so there are no pictures or description from the site here.

page-find-like = Find a similar one on Modrinth
    .tip = I'll search “{ main-nav-catalog }” for the file's name

page-spare = This is an extra copy

page-spare-text = The same mod, version { $version }, is installed next to it, and the game will only use one. It's better to remove this one: use the “Remove” button at the top.

page-requirements = Requirements for { $version }
page-fact-sides = Needed where

page-fact-series = Series

page-fact-addon-to = Add-on to

page-fact-addons = Add-ons

page-fact-needed-by = Needed for

page-fact-requires = Itself requires

page-fact-world = World

page-fact-file = File

page-fact-id = ID

page-fact-license = License

page-modrinth = Page on Modrinth

page-details = More details

page-all = Show all { $n }

page-fewer = Show fewer

page-open-tip = Open this mod's page

page-mark-title = Where to show it

page-mark-auto = Let Modivi decide

page-mark-mods = { pages-tab-mods }

page-mark-libraries = { pages-tab-libraries }

page-reveal = Show the file
    .tip = Opens the folder where this file is

page-news = What's new in { $version } (you have { $have })

page-loading = Loading the description and pictures…

page-error = The description from Modrinth didn't load: { $error }
