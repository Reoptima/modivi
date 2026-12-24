# Texts of src/screens/wait.rs: waiting for a newer game version.

wait-and = { $names } ve { $last }
wait-sentences = { $first } { $then }
wait-looked = { $days ->
        [0] Bugün { $time } itibarıyla bakıldı.
        [1] Dün { $time } itibarıyla bakıldı.
       *[other] Son bakış: { $when }.
    }
wait-count = { $all } moddan { $n } tanesi hazır.

wait-page = Modları bekle
    .about = Onlar olmadan geçmeyeceğin modları işaretle; hangilerinin { $version } için çıktığı “{ main-nav-home }” sayfasında görünsün.
    .go = { $version } sürümünü bekle…
wait-page-next = Sonraki sürümü bekle
    .about = Minecraft'ın yeni sürümü çıkınca hangi modların ona hazır olduğu “{ main-nav-home }” sayfasında görünür.
    .go = Sonrakini bekle
wait-page-waiting = { $n } mod bekleniyor
wait-page-names = { $names }.
wait-who = Modları seç…
wait-stop = Artık bekleme

wait-choose = Minecraft { $version } sürümünü bekle
    .about = Onlar olmadan geçmeyeceğin modları işaretle. İşaretlilerin hepsi { $version } için çıkınca “{ main-nav-home }” sayfasında geçiş düğmesi belirir.
    .ok = Bekle
wait-choose-ready = { $all } moddan { $n } tanesi şimdiden hazır
wait-choose-list = Henüz hazır değil
wait-choose-risk = Bu mod olmadan şurada eşyalar kaybolur: { $place }
wait-choose-held = Kendisi çıktı ama gereken { $kind ->
        [library] kütüphane
       *[mod] mod
    } ({ $needs }) henüz çıkmadı
# The mod is out for the new version, but does not run there beside another one, $needs.
wait-choose-clash = Kendisi çıktı ama şununla birlikte henüz çalışmıyor: { $needs }
wait-choose-stale = Bir yıldan uzun süredir güncellenmedi, hiç çıkmayabilir
wait-choose-updated = { $ago } güncellendi
wait-choose-not-yet = Bu sürüm için henüz çıkmadı
wait-choose-libraries = Kütüphaneleri işaretlemen gerekmez: bir modu, gereken kütüphaneler de çıkınca hazır sayarım.
wait-choose-unknown = { $n ->
        [1] { $names } Modrinth'ten değil, onun hakkında bilgi alamam. Yazarının sayfasına bak.
       *[other] { $names } Modrinth'ten değil, onlar hakkında bilgi alamam. Yazarlarının sayfalarına bak.
    }
wait-choose-net = Sen beklerken Modivi günde bir kez Modrinth'e ve { $loader } sitesine nelerin çıktığını sorar.

wait-home = Minecraft { $version } bekleniyor
wait-home-next = Minecraft'ın sonraki sürümü bekleniyor
    .text = Şu an en yenisi { $version } ve sende o var. Sonraki çıkınca hangi modların ona hazır olduğunu göstereceğim.
wait-home-ready = Beklediğin bütün modlar Minecraft { $version } için çıktı
wait-home-off = { $n ->
        [1] { $names } henüz çıkmadı: geçişte kapatılacak.
       *[other] { $names } henüz çıkmadı: geçişte kapatılacaklar.
    }
wait-home-asking = Nelerin çıktığına bakıyorum…
wait-home-silent = Nelerin çıktığını henüz öğrenemedim. Sonra yeniden deneyeceğim.
wait-home-loader = { $loader } bu sürüm için henüz çıkmadı, onsuz modlar çalışmaz.
wait-home-newer = { $version } çıktı bile; modlar doğrudan onun için çıkabilir.
wait-home-held = Yalnızca { $name } kaldı: kendisi çıktı ama gereken { $kind ->
        [library] kütüphane
       *[mod] mod
    } ({ $needs }) henüz çıkmadı.
# The same, but there it does not run beside another one, $needs.
wait-home-clash = Yalnızca { $name } kaldı: kendisi çıktı ama şununla birlikte henüz çalışmıyor: { $needs }.
# By Modrinth's pages every mod is out; the files themselves are not read yet.
wait-home-files = Yeni sürümler çıktı, geriye dosyaları kontrol etmek kaldı.
wait-home-part = { $n ->
        [1] { $came } çıktı.
       *[other] { $came } çıktı.
    } Hâlâ beklenen: { $rest }.
wait-home-names = Beklenen: { $names }.
wait-home-old = { $site ->
        [none] { $ago } böyleydi: o zamandan beri bağlantı yok.
       *[other] { $ago } böyleydi: o zamandan beri { $site } yanıt vermiyor.
    }
wait-newer = { $version } sürümünü bekle
wait-how = Nasıl geçilir
wait-absent = { $version } için { $n } mod daha bekleniyor
    .about = { $names }. Çıktıklarında buradan kurarsın.
wait-put = { $version } için çıktı: { $names }
    .ok = Kur
wait-missing = Oyun kurulurken bu modlar { $version } için yoktu. Çıktıklarında “{ main-nav-home }” sayfasında “{ wait-put.ok }” düğmesi belirir.
wait-missing-out = { $name }: çıktı bile
