# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Puść plik — sprawdzę, co w nim jest

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Wybierz swoje mody
incoming-kind-mods = Mody (.jar)
incoming-title-packs = Wybierz paczki zasobów
incoming-kind-packs = Paczki zasobów (.zip)
incoming-title-shaders = Wybierz shadery
incoming-kind-shaders = Shadery (.zip)
incoming-title-pack = Wybierz plik modpacka
incoming-kind-pack = Modpacki (.mrpack, .zip)
incoming-title-picture = Wybierz obrazek modpacka
incoming-kind-picture = Obrazki (.png, .jpg, .webp, .gif)
incoming-title-world = Wybierz plik świata
incoming-kind-world = Światy (.mrpack, .zip)

incoming-put-packs = Zainstalować { $n } { $n ->
        [one] paczkę zasobów
        [few] paczki zasobów
       *[many] paczek zasobów
    }?
incoming-put-shaders = Zainstalować { $n } { $n ->
        [one] shader
        [few] shadery
       *[many] shaderów
    }?
incoming-put-files = Zainstalować { $n } { $n ->
        [one] plik
        [few] pliki
       *[many] plików
    }?
incoming-put = Zainstaluj
incoming-put-note = Do folderu gry trafi kopia, a twój plik zostanie na miejscu. { $kind ->
        [pack] Paczka zasobów od razu się włączy; wyłączyć ją można na liście „{ pages-tab-packs }”.
        [shader] Shader od razu się włączy (z kilku — pierwszy); wyłączyć go można na liście „{ pages-tab-shaders }”.
       *[both] Od razu się włączą (z shaderów — pierwszy); wyłączyć je można na listach „{ pages-tab-packs }” i „{ pages-tab-shaders }”.
    }
incoming-datapack = „{ $file }” to paczka danych. Instaluje się ją w świecie, a Modivi jeszcze tego nie umie.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Takich plików Modivi nie instaluje. Zna mody (.jar), paczki zasobów i shadery (.zip), modpacki (.mrpack) i obrazki modpacków.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = W schowku nie ma obrazka. Skopiuj obrazek modpacka na czacie i naciśnij jeszcze raz.
