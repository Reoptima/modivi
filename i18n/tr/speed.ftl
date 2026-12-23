# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = Hız modları, bilgisayarın kaldırabileceği görüş mesafesi ve oyunun belleği.
speed-home = Oyun kasıyor mu? Hangi modların hızlandıracağını ve neyi değiştirmen gerektiğini söyleyeyim.
    .button = Oyunu hızlandır

## The screen
speed-title = Oyun kasıyor mu?
speed-about = Oyunun daha hızlı çalışmasına ne yardım eder: hız modları, onu yavaşlatanlar, dünyayı ne kadar uzağa kadar çizdiği ve ne kadar belleği olduğu.

speed-trouble = Ne engelliyor
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFine ile { $with } birlikte çalışmaz: oyun açılmayabilir ya da daha da çok kasabilir. { $with } kalsın, daha iyi.
    .button = OptiFine'ı kapat
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first } ile { $second } aynı işi yapıyor ve birbirini engelliyor. Biri yeter.
    .button = Kapat: { $second }
# $name: the shader pack.
speed-shaders = “{ $name }” shader'ı açık. Güzel görünür ama ekran kartını en çok yoran şey odur. Oyun kasıyorsa onsuz dene.
    .button = Shader'ı kapat

speed-mods = Hız modları
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] Yalnızca bilinen modlar.
       *[other] Yalnızca milyonlarca oyuncunun kullandığı bilinen modlar.
    } Modrinth'te kontrol edildi: { $game } için varlar.
speed-asking = Modrinth'te { $game } için neler olduğuna bakıyorum…
speed-no-loader = Modlar bir mod yükleyiciyle birlikte kurulur: Fabric, NeoForge ya da başka biri. Bu oyun sürümünde yok.
speed-offline = Olmadı: Modrinth'e sorulamadı. İnternet bağlantını kontrol et.
    .button = Tekrar dene
speed-all-set = Hız için önemli olan her şey zaten kurulu.
# $names: the mods for speed that are here.
speed-already = Zaten kurulu: { $names }
speed-install = Kur
    .tip = Gereken her şeyle birlikte Modrinth'ten indiririm. “{ history-title }”nden kaldırılabilir.
speed-turn-on = Aç
    .tip = Zaten burada, sadece kapalı. Açayım.
# $n: how many mods.
speed-install-all = Hepsini kur: { $n }
    .tip = Gereken her şeyle birlikte Modrinth'ten indiririm. “{ history-title }”ndeki tek tuş her şeyi eski haline getirir.

# What each mod does.
speed-mod-sodium = Dünyayı çok daha hızlı çizer. Genelde saniyedeki kare sayısını en çok o artırır.
speed-mod-embeddium = Dünyayı çok daha hızlı çizer. Forge ve NeoForge için Sodium'dur.
speed-mod-lithium = Dünyanın kendisini hızlandırır: yaratıkları, düzenekleri, fiziği. Oyunda hiçbir şey değişmez.
speed-mod-canary = Dünyanın kendisini hızlandırır: yaratıkları, düzenekleri, fiziği. Forge için Lithium'dur.
speed-mod-ferritecore = Oyun daha az bellek kullanır.
speed-mod-modernfix = Oyun daha hızlı açılır ve daha az bellek kullanır.
speed-mod-immediatelyfast = Ekrandaki ve menülerdeki yazıları, simgeleri ve eşyaları daha hızlı çizer.
speed-mod-entityculling = Duvarların arkasında görünmeyen yaratıkları ve sandıkları çizmez.
speed-mod-moreculling = Zaten görünmeyen blok yüzlerini çizmez, örneğin yaprakların içindekileri.
speed-mod-dynamicfps = Oyun küçültüldüğünde ya da başka bir penceredeyken bilgisayarı neredeyse hiç yormaz.
speed-mod-badoptimizations = Gökyüzü, ışık ve eldeki haritalarla ilgili gereksiz işleri kaldırır.
speed-mod-c2me = Dünyanın yeni yerlerini daha hızlı oluşturur ve yükler.
speed-mod-scalablelux = Işığı daha hızlı hesaplar, böylece dünya daha çabuk yüklenir.
speed-mod-slipstream = Hazır kareleri Mac ekranına daha hızlı getirir.
speed-mod-gla = Oyuna Apple'ın eski OpenGL 4.1'i yerine OpenGL 4.6 verir: karmaşık shader'lar ve Voxy gibi modlar bunu ister. Kodunun bir kısmı kapalı: yapımcısı onu yayınlamıyor.

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = Görüş mesafesi
# $render, $sim: chunks now.
speed-distance-now = Şu an: görüş mesafesi { $render } yığın, simülasyon mesafesi { $sim } yığın
speed-distance-about = Görüş mesafesi, dünyayı ne kadar uzağa kadar gördüğündür. Simülasyon mesafesi, çevrende dünyanın ne kadar uzağa kadar yaşadığıdır: bitkiler büyür, yaratıklar dolaşır. Ne kadar az olursa bilgisayar için o kadar kolay.
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = Bilgisayarda { $gb } GB bellek var. { $render } görüş mesafesini ve { $sim } simülasyon mesafesini kaldırır.
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] Görüş mesafesi zaten daha az, Modivi onu artırmaz.
       *[sim] Simülasyon mesafesi zaten daha az, Modivi onu artırmaz.
    }
speed-distance-ok = { $gb } GB belleği olan bir bilgisayar için tam kıvamında.
speed-distance-set = { $render } ve { $sim } yap
    .tip = Sis yaklaşır ama oyun daha hızlı çalışır. “{ history-title }”nden geri alınabilir.
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = Bellek yetmediğinde oyun takılır veya çöker: o zaman daha fazla ver. Yetiyorsa fazlası oyunu hızlandırmaz. { setup-memory-hint }
speed-no-file = Oyunun henüz kendi ayarları yok. Bir kez aç, mesafe burada değiştirilebilsin.
speed-next-start = Oyun değişiklikleri bir sonraki açılışında kullanır. Her biri “{ history-title }”nden geri alınabilir.
