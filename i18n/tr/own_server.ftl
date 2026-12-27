# Texts of src/own_server/: «Kendi sunucum», a small server in a folder of this computer, held against the player's
# game. The words are those server owners use: the player's game is the client («istemci»), its mods the client pack
# («istemci mod paketi»); a mod is client-side, server-side or needed on both (Modrinth's «İstemci», «Sunucu»,
# «İstemci ve sunucu»).
# [words](term-…) marks words a tip explains (`ui::term`): keep the mark round the same words of your
# language, with the same id. A line of a text may not start with "[".

# The page's name: «Daha fazlası», Ctrl+K and «İstemci mod paketini paylaş» take it from here.
own_server-title = Kendi sunucum
own_server-about = Bu bilgisayardaki bir klasörde duran sunucu: Modivi onun modlarını istemci mod paketiyle karşılaştırır ve eşitlemene yardım eder.
own_server-empty = Sunucunun klasörünü Modivi'ye göster
    .text = Burada [server.properties](term-properties), mods klasörü ve başlatma dosyası bulunur. Modivi sonuçları modivi klasörüne kaydeder. Sunucuyu başlatmaz.
own_server-add-first = Sunucu klasörünü seç
own_server-add = Sunucu ekle
    .tip = Bir sunucu klasörü daha seç
own_server-forget = Listeden çıkar
    .tip = Sunucu yalnızca bu listeden kaybolur. Klasörü ve dosyaları olduğu gibi kalır.
# The title of the system's window for picking a folder.
own_server-pick = Sunucun nerede duruyor?
own_server-reading = Sunucu klasörünü okuyorum…
own_server-checking = Sunucunun modlarını kontrol ediyorum…
# $folder: the folder's path.
own_server-gone = { $folder } klasöründe artık sunucu yok: klasör taşınmış ya da silinmiş.

## What a picked folder is
own_server-is-game = Bu bir oyun klasörü, sunucu klasörü değil
    .text = { $folder } içinde istemcinin dosyaları duruyor. Sunucu için [server.properties](term-properties) dosyasının durduğu klasörü seç.
own_server-as-game = Oyun olarak aç
own_server-not-server = Burada sunucu yok
    .text = { $folder } içinde ne [server.properties](term-properties) var ne de sunucunun kendi yaptığı dosyalar. Sunucunun başlatıldığı klasörü seç.
own_server-both = Burada hem oyun hem sunucu var
    .text = { $folder } içinde hem istemcinin hem sunucunun dosyaları duruyor. Bu klasör sunucu olarak açılsın mı?
    .ok = Sunucu olarak aç

## The server's card
own_server-on = Çalışıyor
own_server-off = Kapalı
# $engine: Fabric, Quilt, Forge, NeoForge, Paper, Spigot or Purpur (names: they stay as they are); $version: its
# version; $mc: the game version.
own_server-runs = { $engine } { $version } · Minecraft { $mc }
own_server-runs-plain = { $engine } · Minecraft { $mc }
own_server-runs-vanilla = Modsuz Minecraft { $mc }
own_server-runs-unknown = { $engine } · oyun sürümü öğrenilemedi
# The game's own server, without a mod loader, while there are mods in its folder.
own_server-mods-idle = Sunucuda [mod yükleyici](term-loader) yok: modlar klasörde kalır ama çalışmaz.
# $address: where it answers ("127.0.0.1:25565"); $online, $max: how many play, and how many may.
own_server-answers = Sunucu [{ $address }](term-address) adresinde cevap veriyor: { $max } oyuncudan { $online } kişi var
    .note = Sunucu çalışırken Modivi onun dosyalarını değiştirmez. Bakıp karşılaştırabilirsin.
own_server-held = Sunucu çalışıyor: dosyaları kullanımda
own_server-silent = [{ $address }](term-address) adresinde kimse cevap vermiyor: sunucu kapalı
own_server-eula-none = Sunucu daha hiç başlatılmamış. İlk başlatılışında eula.txt dosyasını yapar ve hemen durur: [EULA](term-eula)'yı kabul etmeni böyle ister.
own_server-eula-false = eula.txt içinde eula=true yazana kadar sunucu başlamaz. [EULA](term-eula)'yı böyle kabul edersin. Sözleşmeyi oku ve kabul ediyorsan kendin değiştir: Modivi senin yerine kabul etmez.
own_server-eula-read = EULA'yı oku
own_server-eula-open = eula.txt dosyasını aç
    .tip = Dosya bir yazı programında açılır: orada false yerine true yaz ve kaydet
own_server-again = { common-check-again }
    .tip = Sunucu klasörünü bir kez daha oku ve sunucunun çalışıp çalışmadığını sor
own_server-world = Dünyayı aç
    .tip = Bu sunucunun dünyasının haritası, oyuncuları ve gelişimleri. Dünya burada yalnızca görüntülenir: Modivi içinde hiçbir şeyi değiştirmez.
own_server-folder = Klasörü aç
own_server-history = { history-title }
    .tip = Modivi'nin bu sunucuda neleri değiştirdiği. Her değişiklik geri alınabilir.
# $n: how many problems.
own_server-problems = Sunucuyu ne engelliyor ({ $n })

## The server against the player's game, the client
own_server-verdict-in = [İstemci mod paketi](term-client-pack) sunucuyla aynı: onunla oyuncular girebilir
# $n: how many mods.
own_server-verdict-maybe = Modlar aynı ama { $n } modun sürümü başka: sunucu oyuncuları içeri almayabilir
own_server-verdict-out = Bu [istemci mod paketiyle](term-client-pack) sunucuya girilemez
own_server-verdict-game = Sunucunun oyun sürümü ya da [mod yükleyicisi](term-loader) başka
own_server-count-not-on-server = İstemci mod paketindeki { $n } mod sunucuda yok
own_server-count-not-mine = Sunucudaki { $n } mod istemci mod paketinde yok
own_server-count-other = { $n } modun sürümü başka
# $game: the player's game, as the checks name it ("1.21.1 — Fabric 0.16.10").
own_server-mine = İstemci mod paketi — oyununun modları { $game }
own_server-asking-modrinth = Hangi modların [istemci modu](term-client-mod), hangilerinin [sunucu modu](term-server-mod) olduğunu bir de Modrinth'e soruyorum…
# $server, $mine: the game version and loader of each ("1.21.1 — Fabric 0.16.10").
own_server-game-apart = Sunucuda { $server } var, istemcide ise { $mine }. Önce aynı oyun sürümü ve aynı [mod yükleyici](term-loader) gerekir: başka sürümün modları orada çalışmaz.
# $engine: the server's loader.
own_server-loader-where = Modivi sunucunun mod yükleyicisini değiştirmez. O, { $engine } sitesindeki sunucu kurulum programıyla kurulur.
own_server-loader-none = Sunucuda [mod yükleyici](term-loader) yok. O, sunucu kurulum programıyla kurulur, örneğin Fabric sitesindekiyle. Modivi ona dokunmaz.
own_server-to-server = İstemciyle eşitle
    .tip = İstemci mod paketindeki modlardan sunucunun ihtiyaç duyduklarını sunucuya koy, başka sürümde olanları kendi sürümlerinle değiştir ve istemci modlarını kaldır. Önce sana tikli bir liste göstereceğim.
    .ok = Eşitle
    .note = Sunucunun “{ $name }” klasöründe değişiklik yapacağım. Değiştirilen ve kaldırılan her şey bir kopyaya gider: bu sunucunun “{ history-title }” bölümünden geri alabilirsin.
own_server-to-game = Sunucudan al
    .tip = Sunucudaki istemcide olmayan modları ve onların yeni sürümlerini istemciye koy. Önce sana tikli bir liste göstereceğim.
    .ok = Al
    .note = Sunucunun “{ $name }” klasöründeki modları alıp oyununa koyacağım. “{ history-title }” bölümünden geri alabilirsin.
own_server-share = İstemci mod paketini paylaş
    .tip = İstemci mod paketini oyunculara dosya, resim ya da Wi-Fi ile ver. Sunucuyla aynıysa onunla sunucuya girilebilir.
own_server-nothing = Değiştirecek bir şey yok: zaten hepsi aynı
# A batch for a server that is running. $name: the server's folder.
own_server-running = “{ $name }” sunucusu çalışıyor
    .ok = { own_server-again }
    .note = Sunucu çalışırken modlar değiştirilmez: sunucu onları tutuyor, yeni modlar da ancak yeniden başlatınca çalışırdı. Sunucuyu durdur, sonra “{ own_server-again }” düğmesine bas.

## The groups of mods, folded, by where they run; $n: how many in each
own_server-group-both = İstemci ve sunucu ({ $n })
    .text = Bu modlar hem [istemcide](term-client) hem sunucuda gerekli, üstelik aynı sürümlerde: yoksa sunucu oyuncuyu içeri almaz.
own_server-group-server = Sunucu modları ({ $n })
    .text = [Sunucu modları](term-server-mod) sadece sunucuda çalışır: istemcide yoktur, böyle olması gerekir.
own_server-group-game = İstemci modları ({ $n })
    .text = [İstemci modları](term-client-mod) sadece oyunda çalışır: sunucunun bunlara ihtiyacı yok.
own_server-group-unknown = Taraf belirtilmemiş ({ $n })
    .text = Modrinth bu modları tanımıyor, modlar da kendi [taraflarını](term-side) yazmıyor. Sen karar ver.
own_server-group-notes = Sadece bilgi için ({ $n })
# $name: the mod; $mine, $theirs: its version in the player's game and on the server.
own_server-row-other = { $name }: istemcide { $mine }, sunucuda { $theirs }
own_server-row-not-on-server = { $name } — sunucuda yok
own_server-row-not-mine = { $name } — istemcide yok
# $names: the mods' names, joined; $n: how many.
own_server-row-same = Aynı ({ $n }): { $names }
own_server-row-extra = { $name } — sunucudaki bir [istemci modu](term-client-mod): sunucunun başlamasını engelleyebilir
own_server-row-skipped = { $name } — sunucudaki bir [istemci modu](term-client-mod): sunucu onu yüklemez, kaldırabilirsin
own_server-row-unsure-mine = { $name } — istemcide var, sunucuda yok
own_server-row-unsure-theirs = { $name } — sunucuda var, istemcide yok

## The plans' windows: the groups of lines with ticks, and the lines
own_server-group-put = Sunucuya koy
own_server-group-swap = Sunucuda başka sürüm var — istemcidekini koy
own_server-group-extra = İstemci modları — sunucudan kaldır
own_server-group-out = Sadece sunucuda var ama istemci için de gerekli — sunucudan kaldır
own_server-group-unsure = Taraf belirtilmemiş — sunucuya koy
own_server-group-take = İstemciye koy
own_server-group-newer = Sunucuda daha yeni
own_server-group-unsure-game = Taraf belirtilmemiş — istemciye koy
# $name: the mod; $version: its version.
own_server-line-put = { $name } { $version }
own_server-line-take = { $name } { $version }
# $from: the version on the server; $to: the player's; $newer: "theirs" when the server's is the newer one.
own_server-line-swap = { $name }: { $from } sürümünden { $to } sürümüne{ $newer ->
        [theirs] {" "}(sunucudaki daha yeni)
       *[no] {""}
    }
# $from: the player's version; $to: the server's.
own_server-line-newer = { $name }: { $from } sürümünden { $to } sürümüne
own_server-line-out = { $name }
# Under «Olduğu gibi kalacaklar» of the window.
own_server-kept = { $name } — sunucu modu, kalıyor

## A plugin server's plugins (Paper, Spigot, Purpur). $n: how many.
own_server-plugins = Eklentiler ({ $n })
own_server-plugins-none = plugins klasörü henüz boş.
own_server-plugins-update-all = Hepsini güncelle ({ $n })
    .tip = Bu sunucu için Modrinth'teki yeni sürümler. Önce neyin yeni olduğunu göstereceğim.
# The tip of a plugin's switch.
own_server-plugin-is-on = Eklenti açık. Kapatılan eklenti klasörde kalır, sunucu onu sadece yüklemez.
own_server-plugin-is-off = Eklenti kapalı. Aç, sunucu bir sonraki başlayışında yüklesin.
# Under a plugin's name, after its version.
own_server-plugin-for-paper = sadece Paper için
own_server-plugin-not-on-modrinth = Modrinth'te yok
own_server-plugin-settings = Ayarlar
# $version: the new version.
own_server-plugin-update = { $version } sürümüne güncelle
own_server-settings = Sunucu ayarları
    .tip = Sunucu özellikleri (server.properties) ve sunucunun diğer ayar dosyaları, mod ayarlarıyla aynı pencerede
    .mods = Sunucu özellikleri (server.properties) ve config klasöründeki sunucu modlarının ayarları, oyunun mod ayarlarıyla aynı pencerede
# Why a file in the plugins folder is not read: in own_server-plugin-bad as $why.
own_server-not-plugin = bu bir eklenti değil
own_server-plugin-is-mod = bu bir mod, eklenti değil: Paper ve Spigot modları çalıştırmaz
own_server-plugin-broken = plugin.yml dosyası okunamıyor
# $file: the file; $why: one of the three above.
own_server-plugin-bad = plugins klasöründe “{ $file }” duruyor: { $why }. Muhtemelen orada fazlalık.
own_server-plugin-twice = “{ $name }” eklentisi iki kez duruyor. Sunucu sadece birini yükler, eskisini kaldırmak daha iyi.
# $dep: the plugin it needs, by its name.
own_server-plugin-needs = “{ $name }” eklentisi “{ $dep }” eklentisine ihtiyaç duyuyor, ama o yok. O olmadan “{ $name }” başlamaz.
# $api: the game version the plugin is made for (its api-version); $mc: the server's.
own_server-plugin-newer = “{ $name }” Minecraft { $api } ve daha yenisi için yapılmış, sunucu ise { $mc }. Sunucu onu yüklemez.
own_server-plugin-paper-only = “{ $name }” sadece Paper'da çalışır, bu sunucu ise Spigot.
