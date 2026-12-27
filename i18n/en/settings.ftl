# Texts of src/settings.rs: a mod's and a shader pack's own settings, changed in Modivi.

settings-mod-title = “{ $name }” settings
settings-mod-about = The same settings as in the mod itself. Anything saved can be undone in “{ history-title }”.
settings-server-about = Settings files on the server. Anything saved can be undone in “{ history-title }” of this server.
# The head of every settings file of a server with mods: its own files and its mods'.
settings-server-all-about = The settings files of the server and its mods. Broken ones come first: the server may fail to start because of them. Anything saved can be undone in “{ history-title }” of this server.
settings-shader-title = Shader “{ $name }”
settings-shader-about = The same settings as in Iris. They take effect when the game starts with this shader.
settings-all-title = Mod settings
settings-all-about = The settings files of all mods, and the shaders. Broken ones are at the top: the game may not start because of them.
settings-search = Find a setting
settings-loading = Reading the settings…
settings-save = Save
    .tip = First shows what will change. The old file goes to the backup, so it can be brought back.
settings-undo = Undo changes
    .tip = Put everything back the way it is in the file now
settings-undo-ask = Undo changes?
    .text = Everything goes back to the way it is in the file now.
    .stay = Keep them
settings-changed = { $n ->
        [one] { $n } setting changed, not saved yet
       *[other] { $n } settings changed, not saved yet
    }
settings-changed-some = There are changes, not saved yet
settings-defaults = Reset
    .tip = Set all the shader's settings the way its author meant them

settings-leave = Save the changes?
    .text = Settings were changed but not saved yet.
settings-leave-drop = Don't save
settings-leave-stay = Stay

settings-check = Check what will change
    .text = Is everything right? If something moved by accident, press “Put back” next to it.
settings-check-warn = If a value doesn't fit, a mod or shader may break and the game may not start. Then you can put it back in “{ history-title }”.
settings-check-wait = Wait a couple of seconds and look at the list: maybe something changed by accident
settings-check-back = Back to settings
    .tip = Don't save anything yet
settings-check-keep = Put back
    .tip = Keep it as it was: { $value }
settings-check-new = New setting: { $value }
settings-check-gone = Removed from the file, was: { $value }
settings-check-text-only = Text changed in “{ $file }”.

settings-none = This mod has no settings files Modivi can change.
settings-nothing-found = Nothing found.
settings-key-tip = In the file: { $key }
settings-tip-range = Can be from { $from } to { $to }
settings-tip-default = Default: { $value }
settings-default = Default
    .tip = Set back to what the mod intends: { $value }
settings-on = on
settings-off = off
settings-more = Show { $n } more
settings-as-text = As text
    .tip = Show the whole file as it is written, and fix it by hand
settings-as-list = As a list
settings-file-gone = This file isn't there yet: the mod writes it again when the game starts.
settings-locked = Modivi doesn't change this file: its letters are stored the old way and would get spoiled when saving.
settings-only-lists = There are only lists here. They can be fixed by opening the file as text.
settings-not-sure = Modivi does not fully understand this file: it can only be changed as text, and Modivi will not check it for errors.
settings-text-ok = No errors
settings-text-bad = Error on line { $line }: { $why }.

settings-broken-title = This file is broken
settings-broken-text = Error on line { $line }: { $why }. While the file is like this, the game may not start.
settings-back-good = Put back as it was
    .tip = Put back the last good copy of this file — Modivi keeps them itself
settings-reset = Reset
    .tip = Move the file to the backup: the mod writes it again, the way it's meant, when the game starts.
settings-mend = Fix by hand

settings-why-empty = the file is empty
settings-why-cut = the file ends too early, a closing bracket is missing
settings-why-quote = quotes are not closed
settings-why-comment = a comment is not closed
settings-why-colon = there's no colon after a setting's name
settings-why-comma = a comma is missing between settings
settings-why-extra = there's something extra after the end of the file
settings-why-odd = something unclear is written here

settings-shader-none = This shader has no settings of its own.
settings-shader-main = Main
settings-shader-profile = Profile
    .tip = Ready-made sets of settings from the shader's author: from the fastest to the most beautiful
settings-shader-own = Custom

# In place of the lists when there is nothing in them.
settings-all-empty = No settings yet. Mods create their settings files when the game runs with them.
settings-all-broken = Broken
settings-all-mods = Mods
settings-all-shaders = Shaders
# Over a server's own files (server.properties and the like), in the list of a server's settings.
settings-all-server = Server files
settings-all-other = Other files
    .text = These files couldn't be matched to a mod by their name.
settings-all-files = { $n ->
        [one] { $n } settings file
       *[other] { $n } settings files
    }
settings-all-broken-pill = broken

settings-rejected = This value doesn't fit. I kept the previous one.

## File navigation, sources and external changes
settings-unread = Could not read the file. { $why }
settings-shader-new = Saving will create this file.
settings-invalid = Check the value and its format.
settings-source-mod = Author's language file
settings-source-file = Comment in the file
settings-source-key = Modivi derived the name from the key.
settings-source = Where this name comes from
settings-tip-text = Modivi tip · Open as text to see this file with your edits.
settings-external = The file changed or is unavailable. Your draft is still in this window.
settings-initial = When opened
settings-on-disk = On disk
settings-draft = Draft
settings-compare = Compare versions
settings-take-disk = Discard my edits to this file
settings-keep-mine = Apply my values
settings-no-merge = The values cannot be merged safely. Copy any text you need from the draft before discarding it.
settings-old-copy = This valid copy may predate recent edits. Check it before replacing the file.
settings-files-changed = Files edited · { $n }
settings-files-tip = Choose files in the next step. Other edits stay in the editor.
