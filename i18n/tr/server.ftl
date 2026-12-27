server-title = Sunucuyu kontrol et

server-about = Oyundaki listendeki (“Çok Oyunculu”) sunuculara ve adresini yazdığın sunucuya, oyunun kendisinin sorduğu gibi sorarım. Sadece bu pencere açıkken.
# The field for any server's address, not only those in the game's list: its tip, the grey words in it
# while it is empty, and the button next to it.
server-address = Sunucu adresi
    .hint = Sunucu adresi: play.example.org ya da 192.168.1.5
    .check = Kontrol et

server-empty = Oyunda henüz sunucu yok.

server-empty-how = Yukarıya bir adres yaz ya da sunucuyu oyunun içinden ekle: “Çok Oyunculu”ya, sonra “Sunucu Ekle”ye bas. Ardından burada “Tekrar kontrol et”e bas.

server-asking = Sunucuya soruyorum…

server-again = { common-check-again }
    .tip = Bütün sunuculara yeniden sor. Sunucu listesini de yeniden okurum.

server-verdict-in = İçeri alır

server-verdict-version = Sürüm uyuyor

server-verdict-maybe = Almayabilir

server-verdict-out = İçeri almaz

server-verdict-gone = Cevap vermiyor

server-no-name = Böyle bir adres yok. Oyunda doğru yazılıp yazılmadığına bak.

server-closed = Sunucu cevap vermiyor: kapalı ya da adresi veya [portu](term-port) farklı.

server-silent = Bu adreste bir şey var ama Minecraft sunucusu gibi cevap vermiyor.

server-same-game = Oyun sürümü aynı: { $version }.
    .named = Oyun sürümü aynı: { $version } ({ $server }).

server-other-game = Sunucuda { $theirs } sürümü var, sende ise { $mine }. Oyun “Uyumsuz sürüm!” diyecek: sunucuyla aynı sürüm gerekiyor.
    .unnamed = Sunucuda başka bir oyun sürümü var, sende ise { $mine }. Oyun “Uyumsuz sürüm!” diyecek: sunucuyla aynı sürüm gerekiyor.

server-players = Oynayan: { $max } kişiden { $online }.
    .only = Oynayan: { $online }.
    .hidden = Sunucu kaç kişinin oynadığını söylemiyor.

server-players-names = Oynayan: { $max } kişiden { $online } — { $names }.
    .only = Oynayan: { $online } — { $names }.

server-full = Sunucu dolu: biri çıkınca seni içeri alır.

server-other-loader = Sunucuda { $theirs } modları var, sende ise { $mine }: bu modlarla oraya girilmez.

server-mods-none = Sunucuda oyunun da ihtiyaç duyduğu mod yok.

server-mods-same = Sunucunun bütün modları sende de var, aynı sürümlerde ({ $n }).

server-mods-missing = Sunucuda olan bazı modlar sende yok ({ $n }): { $names }.

server-get = Eksikleri kur ({ $n })
    .tip = Bu modları Modrinth'te, sunucudakiyle aynı sürümde bulurum ve neyi kuracağını sorarım.

server-get-looking = Modrinth'te arıyorum…
server-refused = Geçen sefer sunucu seni içeri almadı: { $n } mod eksikti
server-refused-get = Kur
    .tip = Bu modları oyunun için Modrinth'te bul ve neyin kurulacağını sor

server-mod-other = { $name }: sunucuda { $theirs }, sende { $ours }.

server-mod-versions = Diğer sürümler
    .tip = Bu modun bütün sürümleri: sunucudakini kurabilirsin.

server-mods-cut = Sunucu mod listesinin tamamını göndermedi: çok uzun. Gelenleri kontrol ettim.

server-neoforge = Sunucu NeoForge kullanıyor: hangi modları olduğunu önceden söylemiyor. Sadece oyun sürümünü kontrol ettim. Mod listesi genelde sunucunun sitesinde ya da sahibindedir.

server-no-mods = Sunucu hangi modları olduğunu söylemiyor: normal sunucular ve Fabric sunucuları böyle yapar. Sadece oyun sürümünü kontrol ettim. Mod listesi genelde sunucunun sitesinde ya da sahibindedir.

server-ms = Yanıt: { $ms } ms

server-get-title = “{ $server }” sunucusu için modlar kurulsun mu?
    .ok = Kur

server-get-note = Modları sadece Modrinth'ten alırım ve her dosyayı kontrol ederim.

server-group-same = Sende yok — Modrinth'ten sunucudakiyle aynı sürümü indir

server-group-near = Modrinth'te bu sürüm yok — başka bir sürüm kurulsun mu? Sunucu onunla seni içeri almayabilir.
server-group-newest = Sunucu için eksikti: oyunun için en yeni sürüm

server-get-line = { $name } { $version }

server-near-line = { $name }: sunucuda { $theirs }, Modrinth'te { $ours } var

server-get-not-found = Oyunun için Modrinth'te bulunamadı ({ $n }): { $names }. Nereden alacağını sunucunun sahibine sor: birçok sunucunun kendi mod paketi dosyası vardır. Şu an internet yoksa sonra tekrar dene.

server-get-none = Bu modları oyunun için Modrinth'te bulamadım. Sunucunun sahibinden mod paketi dosyasını iste.
