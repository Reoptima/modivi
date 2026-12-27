# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Lass die Datei los – ich schaue, was drin ist

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Wähl deine Mods aus
incoming-kind-mods = Mods (.jar)
incoming-title-packs = Wähl Ressourcenpakete aus
incoming-kind-packs = Ressourcenpakete (.zip)
incoming-title-shaders = Wähl Shader aus
incoming-kind-shaders = Shader (.zip)
incoming-title-pack = Wähl eine Modpack-Datei aus
incoming-kind-pack = Modpacks (.mrpack, .zip)
incoming-title-picture = Wähl ein Modpack-Bild aus
incoming-kind-picture = Bilder (.png, .jpg, .webp, .gif)
incoming-title-world = Wähl eine Weltdatei aus
incoming-kind-world = Welten (.mrpack, .zip)

incoming-put-packs = { $n ->
        [one] { $n } Ressourcenpaket installieren?
       *[other] { $n } Ressourcenpakete installieren?
    }
incoming-put-shaders = { $n } Shader installieren?
incoming-put-files = { $n ->
        [one] { $n } Datei installieren?
       *[other] { $n } Dateien installieren?
    }
incoming-put = Installieren
incoming-put-note = Eine Kopie kommt in den Spielordner, deine Datei bleibt, wo sie ist. { $kind ->
        [pack] Das Ressourcenpaket wird sofort eingeschaltet; ausschalten kannst du es in der Liste „{ pages-tab-packs }“.
        [shader] Der Shader wird sofort eingeschaltet (von mehreren der erste); ausschalten kannst du ihn in der Liste „{ pages-tab-shaders }“.
       *[both] Sie werden sofort eingeschaltet (von den Shadern der erste); ausschalten kannst du sie in den Listen „{ pages-tab-packs }“ und „{ pages-tab-shaders }“.
    }
incoming-datapack = „{ $file }“ ist ein Datenpaket. Es gehört in eine Welt, und das kann Modivi noch nicht.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Solche Dateien installiert Modivi nicht. Es kennt Mods (.jar), Ressourcenpakete und Shader (.zip), Modpacks (.mrpack) und Bilder von Modpacks.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = In der Zwischenablage ist kein Bild. Kopiere das Modpack-Bild im Chat und drück noch einmal.
