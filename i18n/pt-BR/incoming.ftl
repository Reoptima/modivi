# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Solte o arquivo e eu vejo o que tem dentro

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Escolha seus mods
incoming-kind-mods = Mods (.jar)
incoming-title-packs = Escolha pacotes de recursos
incoming-kind-packs = Pacotes de recursos (.zip)
incoming-title-shaders = Escolha shaders
incoming-kind-shaders = Shaders (.zip)
incoming-title-pack = Escolha um arquivo de modpack
incoming-kind-pack = Modpacks (.mrpack, .zip)
incoming-title-picture = Escolha uma imagem de modpack
incoming-kind-picture = Imagens (.png, .jpg, .webp, .gif)
incoming-title-world = Escolha um arquivo de mundo
incoming-kind-world = Mundos (.mrpack, .zip)

incoming-put-packs = Instalar { $n } { $n ->
        [one] pacote de recursos
       *[other] pacotes de recursos
    }?
incoming-put-shaders = Instalar { $n } { $n ->
        [one] shader
       *[other] shaders
    }?
incoming-put-files = Instalar { $n } { $n ->
        [one] arquivo
       *[other] arquivos
    }?
incoming-put = Instalar
incoming-put-note = Uma cópia vai para a pasta do jogo, e o seu arquivo fica onde está. { $kind ->
        [pack] O pacote de recursos já vem ativado; dá para desativar na lista “{ pages-tab-packs }”.
        [shader] O shader já vem ativado (de vários, o primeiro); dá para desativar na lista “{ pages-tab-shaders }”.
       *[both] Eles já vêm ativados (dos shaders, o primeiro); dá para desativar nas listas “{ pages-tab-packs }” e “{ pages-tab-shaders }”.
    }
incoming-datapack = “{ $file }” é um pacote de dados. Ele vai dentro de um mundo, e o Modivi ainda não sabe fazer isso.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = O Modivi não instala arquivos assim. Ele entende mods (.jar), pacotes de recursos e shaders (.zip), modpacks (.mrpack) e imagens de modpacks.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = Não há imagem na área de transferência. Copie a imagem do modpack no chat e aperte de novo.
