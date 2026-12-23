# Texts of src/world/copies_view.rs: «Копии» in a world's window.

copies_view-elsewhere = Bu dünya başka bir oyunun klasöründe. O oyunu Modivi'de seç, kopyaları burada görünür.

## A copy made now
copies_view-make = Dünyayı şimdi kopyala
# "backups": the folder's own name, as it is.
copies_view-make-where = Kopya, “backups” klasöründeki tek bir dosyadır: oyun da kendi kopyalarını oraya koyar.
copies_view-make-game = Oyun açık. Onu kapat, sonra kopyalanabilir.
# $error: why, a small letter first.
copies_view-make-cannot = Kopyalanamaz: { $error }
# $need, $free, $lack: sizes ("1,2 ГБ").
copies_view-make-room = En fazla { $need } yer kaplar, diskte { $free } boş.
copies_view-make-need = En fazla { $need } yer kaplar.
copies_view-make-go = Kopya oluştur
# Under «Скопировать мир сейчас» and in the question before a world is put back.
copies_view-short = Yer yetmiyor: { $need } gerekiyor, diskte { $free } boş. { $lack } daha yer aç.

## While it goes. $got, $all: sizes
copies_view-waits = Diğer işleri bitirince başlayacağım
copies_view-paused = İş duraklatıldı
copies_view-paused-note = Bu pencereyi kapatıp yukarıdaki “{ queue-go-on }” düğmesine basınca başlayacağım.
copies_view-starts = Başlıyorum…
copies_view-waits-game = Oyunu kapat, ben de başlayayım
copies_view-copying = Dünya kopyalanıyor: { $got } / { $all }
copies_view-copying-note = Bu pencereyi kapatabilirsin: kopya kendiliğinden tamamlanır. Oyunu henüz açma, yoksa kopyalama durur.
copies_view-checking = Kopyanın tam olup olmadığına bakıyorum
copies_view-putting = Dünya geri getiriliyor: { $got } / { $all }
copies_view-putting-note = Bu pencereyi kapatabilirsin: dünya kendiliğinden geri gelir. Oyunu henüz açma, yoksa dünya şimdiki gibi kalır.

## The copies there are
copies_view-reading = Hangi kopyalar var, bakıyorum…
# A number stands after it.
copies_view-list = Bu dünyanın kopyaları
copies_view-none = Henüz yok. Oyunun kendisinde yapılan kopyalar da burada görünür.
# $days: how many days ago; $time: "14:05"; $when: "20 декабря, 14:20".
copies_view-when = { $days ->
        [0] Bugün, { $time }
        [1] Dün, { $time }
       *[other] { $when }
    }
copies_view-broken = Dosya bozuk ya da sonuna kadar yazılmamış: dünya bundan geri getirilemez
copies_view-folder = Kopyanın dosyasını göster
# For a screen reader: which copy the button is of.
copies_view-folder-name = Kopyanın dosyasını göster: { $when }
copies_view-back = Geri getir…
copies_view-back-name = Dünyayı kopyadan geri getir: { $when }
copies_view-drop = Kopyayı sil
copies_view-drop-name = Kopyayı sil: { $when }
copies_view-note = Başka dünyalarınkiler de içinde, birkaç kopyayı birden ortak listeden silebilirsin.
    .link = Listeyi aç

## The question before the world is put back. $when: "20 декабря, 14:20"
copies_view-ask = “{ $world }” dünyası kopyadan geri getirilsin mi?
copies_view-ask-now = Şimdi
copies_view-ask-then = Sonra
# When the world was last played.
copies_view-ask-played = { $days ->
        [0] Bugün { $time } oynandı
        [1] Dün { $time } oynandı
       *[other] { $when } oynandı
    }
# The world as it was when the copy was made.
copies_view-ask-as = { $days ->
        [0] Bugün { $time } nasılsa öyle
        [1] Dün { $time } nasılsa öyle
       *[other] { $when } nasılsa öyle
    }
copies_view-ask-lost = Dünyada { $when } sonrasında yapılan her şey kaybolur: yeni yapılar, eşyalar, keşfedilen yerler.
copies_view-ask-same = Dünya o zamandan beri değişmedi: şimdi de kopyadakiyle aynı.
copies_view-ask-backup = Şimdiki dünya bütün olarak yedeğe gider. Fikrini değiştirirsen onu “{ history-title }” bölümünden geri getir.
# In place of when it was last played: the game has no such world.
copies_view-ask-gone = Dünya oyunda yok
copies_view-ask-appears = Dünya, oyunun dünya listesinde yeniden görünür. Fikrini değiştirirsen bunu “{ history-title }” bölümünden geri al.
# $mc: the version the copy is from; $now: the game's. The first: $mc is the newer one.
copies_view-ask-newer = Kopya Minecraft { $mc } sürümünden, oyun ise şimdi { $now }. Bu dünyayı { $mc } sürümünde aç: daha eski bir sürüm onu kayıplarla açar ya da hiç açmaz.
copies_view-ask-older = Kopya Minecraft { $mc } sürümünden, oyun ise şimdi { $now }. Dünyayı açtığında oyun onu { $now } sürümüne dönüştürür. Kopyanın kendisi değişmez.
copies_view-ask-stays = Kopya yerinde kalır, bir daha kullanılabilir.
copies_view-ask-room = Diskte { $need } gerekiyor, { $free } boş.
copies_view-ask-close = Bundan önce oyunu kapat.
copies_view-ask-go = Dünyayı geri getir
