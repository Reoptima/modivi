# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Relâche le fichier – je regarde ce qu'il contient

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Choisis tes mods
incoming-kind-mods = Mods (.jar)
incoming-title-packs = Choisis des packs de ressources
incoming-kind-packs = Packs de ressources (.zip)
incoming-title-shaders = Choisis des shaders
incoming-kind-shaders = Shaders (.zip)
incoming-title-pack = Choisis un fichier de modpack
incoming-kind-pack = Modpacks (.mrpack, .zip)
incoming-title-picture = Choisis une image de modpack
incoming-kind-picture = Images (.png, .jpg, .webp, .gif)
incoming-title-world = Choisis un fichier de monde
incoming-kind-world = Mondes (.mrpack, .zip)

incoming-put-packs = Installer { $n } { $n ->
        [one] pack de ressources
       *[other] packs de ressources
    } ?
incoming-put-shaders = Installer { $n } { $n ->
        [one] shader
       *[other] shaders
    } ?
incoming-put-files = Installer { $n } { $n ->
        [one] fichier
       *[other] fichiers
    } ?
incoming-put = Installer
incoming-put-note = Une copie va dans le dossier du jeu, et ton fichier reste où il est. { $kind ->
        [pack] Le pack de ressources s'active tout de suite ; tu peux le désactiver dans la liste « { pages-tab-packs } ».
        [shader] Le shader s'active tout de suite (de plusieurs, le premier) ; tu peux le désactiver dans la liste « { pages-tab-shaders } ».
       *[both] Ils s'activent tout de suite (des shaders, le premier) ; tu peux les désactiver dans les listes « { pages-tab-packs } » et « { pages-tab-shaders } ».
    }
incoming-datapack = « { $file } » est un pack de données. Il se met dans un monde, et Modivi ne sait pas encore le faire.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Modivi n'installe pas ce genre de fichier. Il connaît les mods (.jar), les packs de ressources et les shaders (.zip), les modpacks (.mrpack) et les images de modpacks.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = Il n'y a pas d'image dans le presse-papiers. Copie l'image du modpack dans le chat et appuie à nouveau.
