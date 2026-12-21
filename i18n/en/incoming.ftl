# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Let go of the file and I'll see what's in it

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Choose your mods
incoming-kind-mods = Mods (.jar)
incoming-title-packs = Choose resource packs
incoming-kind-packs = Resource packs (.zip)
incoming-title-shaders = Choose shaders
incoming-kind-shaders = Shaders (.zip)
incoming-title-pack = Choose a modpack file
incoming-kind-pack = Modpacks (.mrpack, .zip)
incoming-title-picture = Choose a modpack picture
incoming-kind-picture = Pictures (.png, .jpg, .webp, .gif)
incoming-title-world = Choose a world file
incoming-kind-world = Worlds (.mrpack, .zip)

incoming-put-packs = Install { $n } { $n ->
        [one] resource pack
       *[other] resource packs
    }?
incoming-put-shaders = Install { $n } { $n ->
        [one] shader
       *[other] shaders
    }?
incoming-put-files = Install { $n } { $n ->
        [one] file
       *[other] files
    }?
incoming-put = Install
incoming-put-note = A copy goes into the game's folder, and your file stays where it is. { $kind ->
        [pack] The resource pack is switched on right away; you can switch it off in the “{ pages-tab-packs }” list.
        [shader] The shader is switched on right away (of several, the first); you can switch it off in the “{ pages-tab-shaders }” list.
       *[both] They are switched on right away (of the shaders, the first); you can switch them off in the “{ pages-tab-packs }” and “{ pages-tab-shaders }” lists.
    }
incoming-datapack = “{ $file }” is a data pack. It goes into a world, and Modivi can't do that yet.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Modivi doesn't install files like this. It works with mods (.jar), resource packs and shaders (.zip), modpacks (.mrpack) and modpack pictures.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = There's no picture on the clipboard. Copy the modpack picture in the chat and press again.
