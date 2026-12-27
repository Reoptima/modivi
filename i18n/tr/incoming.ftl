# Texts of src/screens/incoming.rs: files dropped onto the window or picked in the system's window, a picture pasted.

# Over the whole window while a pack file is dragged onto it.
incoming-drop = Bırak — içinde ne olduğuna bakayım

## The system's window for picking files: what it says at its top, and the kind of files it shows
incoming-title-mods = Modlarını seç
incoming-kind-mods = Modlar (.jar)
incoming-title-packs = Kaynak paketlerini seç
incoming-kind-packs = Kaynak paketleri (.zip)
incoming-title-shaders = Shader'ları seç
incoming-kind-shaders = Shader'lar (.zip)
incoming-title-pack = Bir mod paketi dosyası seç
incoming-kind-pack = Mod paketleri (.mrpack, .zip)
incoming-title-picture = Bir mod paketi resmi seç
incoming-kind-picture = Resimler (.png, .jpg, .webp, .gif)
incoming-title-world = Bir dünya dosyası seç
incoming-kind-world = Dünyalar (.mrpack, .zip)

incoming-put-packs = { $n } kaynak paketi kurulsun mu?
incoming-put-shaders = { $n } shader kurulsun mu?
incoming-put-files = { $n } dosya kurulsun mu?
incoming-put = Kur
incoming-put-note = Oyun klasörüne bir kopya konur, senin dosyan yerinde kalır. { $kind ->
        [pack] Kaynak paketi hemen açılır; “{ pages-tab-packs }” listesinden kapatabilirsin.
        [shader] Shader hemen açılır (birkaç taneyse ilki); “{ pages-tab-shaders }” listesinden kapatabilirsin.
       *[both] Hemen açılırlar (shader'lardan ilki); “{ pages-tab-packs }” ve “{ pages-tab-shaders }” listelerinden kapatabilirsin.
    }
incoming-datapack = “{ $file }” bir veri paketi. Bir dünyaya kurulur ve Modivi bunu henüz yapamıyor.
# Dropped onto the window: files (or a folder) none of the above, so nothing happens with them.
incoming-other = Modivi böyle dosyaları kurmaz. Modları (.jar), kaynak paketlerini ve shader'ları (.zip), mod paketlerini (.mrpack) ve mod paketi resimlerini tanır.

# After «Вставить картинку» when the clipboard holds no picture.
incoming-no-picture = Panoda resim yok. Sohbette mod paketi resmini kopyala ve yeniden bas.
