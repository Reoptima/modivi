# Texts of src/ui/term.rs: what the words marked [words](term-…) in other texts mean, in plain words. A tip
# shows one on hovering the dotted words, or when Tab reaches them; a screen reader says it after the words.
# No marks inside these texts.

term-client = İstemci — oyuncunun sunucuya girmek için kullandığı, kendi bilgisayarındaki Minecraft oyunu. Burada bu, Modivi'deki oyunun.
term-client-pack = İstemci mod paketi — oyuncuların sunucuya girmek için kurduğu modlar: sunucunun ihtiyaç duyduğu her şey ve kolaylık için istemci modları. Burada bu, oyununun modları.
term-client-mod = İstemci modu sadece oyuncunun oyununda çalışır: arayüz, mini harita, shader'lar, hızlandırma. Sunucunun buna ihtiyacı yok: bazı mod yükleyicileri onu sunucuda atlar, bazılarında ise sunucunun başlamasını engelleyebilir.
term-server-mod = Sunucu modu sadece sunucuda çalışır: yedekler, oyuncu yetkileri, yapıları koruma. Oyuncuların kurmasına gerek yok.
term-side = Modun tarafı — nerede çalıştığı: istemcide, sunucuda ya da hem orada hem burada. Bunu modun yazarı Modrinth'te ya da modun kendi dosyasında yazar.
term-loader = Mod yükleyici — modları çalıştıran program: Fabric, Quilt, Forge ya da NeoForge. Bir yükleyicinin modları başkasında çalışmaz, bu yüzden sunucuda ve istemcide aynısı olmalı.
term-eula = EULA — Mojang'ın Minecraft lisans sözleşmesi: oyunu ve sunucuyu çalıştıran herkes için kurallar. Kabul edilmeden sunucu başlamaz.
term-address = Bu bilgisayardaki sunucunun adresi. 127.0.0.1 bu bilgisayarın kendisi, iki noktadan sonraki sayı ise porttur: oyuncular sunucuya onun üzerinden girer. Minecraft'ın olağan portu 25565.
term-properties = server.properties — sunucu özellikleri: sunucunun ana ayar dosyası. İçinde oyun modu, zorluk, kaç oyuncu alınacağı ve port var. Sunucu bu dosyayı ilk başlatılışında yapar.
term-java = Java — Minecraft'ın bilgisayarda üzerinde çalıştığı program. Oyunun yeni sürümleri yeni Java ister; Minecraft başlatıcısı gerekeni kendisi kurar.
term-ram = Bellek (RAM) — bilgisayarın, açık programların çalıştığı belleği. Yetmediğinde programlar yavaşlar ya da kapanır.
term-game-memory = Oyunun belleği — oyunun bilgisayarın RAM'inden ne kadar kullanabileceği. Başlatıcıda ayarlanır. Az olursa oyun yavaşlar ve çöker, çok olursa bütün bilgisayar yavaşlar.
term-jvm-args = JVM bağımsız değişkenleri — Minecraft başlatıcısındaki kurulumda Java'nın ayar satırı. İçindeki -Xmx'ten sonraki sayı oyunun ne kadar bellek kullanabileceğini gösterir: -Xmx6G, 6 GB demek.
term-port = Port — bilgisayarda oyunun sunucuya bağlandığı “kapının” numarası. Adreste iki noktadan sonra yazılır. Minecraft'ın olağan portu 25565.
term-chunk = Chunk — dünyanın 16 × 16 bloklu parçası. Oyun dünyayı chunk'larla oluşturur, saklar ve gösterir; görüş mesafesi de chunk ile sayılır.
term-datapack = Veri paketi — dünya için bir veri takımı: tarifler, yapılar, yeni kurallar. Genelde dünyanın klasöründe durur ve sadece orada çalışır.
term-no-spawn = Meşalelerden ve başka bloklardan ışık olan yerde canavar doğmaz; cam, yaprak, buz, alt basamak levha, toprak yol ya da tarım arazisi üstünde; iki bloktan az yükseklik olan yerde; suda ve raylarda; dünyanın doğma noktasına 24 bloktan yakın yerde; “Mantar Arazileri” ve “Karanlık Derinlikler” biyomlarında. Canavarlar bir oyuncuya 24 bloktan yakın da doğmaz. Örümceğe bir blok yükseklik yeter ama daha geniş yer gerekir, endermana üç blok: katman onların yerlerini işaretlemez. Balçıkların ve boğukların kendi kuralları vardır.
term-portal-search = Oyunun geçit aradığı yer: öbür taraftaki gerekli noktanın çevresinde bir kare; Nether'da her yöne 16 blok, Dünya'da 128 blok, her yükseklikte. Oyun içindeki en yakın geçidi seçer, hiç yoksa noktanın yanına yeni bir tane yapar.
term-portal-one-way = Tek yönlü geçit, bir geçide götürür ama oradan dönüş ona değil, üçüncü bir geçide çıkar. Oyun çiftleri hatırlamaz: her geçişte öbür taraftaki en yakın geçidi yeniden arar.
term-fresh = Yepyeni bir sürümde hatalar daha sık olur: henüz az kişi denedi. Yapımcı bunları genelde çabuk düzeltir, bu yüzden bir iki gün beklemek daha iyi.
