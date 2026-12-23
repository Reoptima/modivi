# Texts of src/world/copies_all_view.rs: «Копии миров» of «Место на диске», unfolded, and the question before copies are
# deleted for good. "The newest" copy (самая новая) and "the last" one (последняя, единственная: no other is left) are two
# different things: do not use one word for both.

# The button of the row «Копии миров», and the link under «Можно освободить»: only opens the list, picks nothing.
copies_all_view-show = Kopyaları göster
copies_all_view-hide = Daralt
# Under «Можно освободить». $size: "14,0 ГБ".
copies_all_view-also = Dünya kopyaları { $size } daha yer kaplıyor.
copies_all_view-about = Bir dünyaya bir şey olursa kopyadan geri getirilebilir. Artık gerekmeyenleri işaretle.
copies_all_view-none = Henüz dünya kopyası yok. Dünyanın penceresindeki “{ world-tab-copies }” sekmesinde kopya yapabilirsin.
copies_all_view-extra = En yeniler dışında hepsini seç
copies_all_view-delete = Seçilenleri sil
# After a world's name. $size: all of them together.
copies_all_view-head = { $n ->
        [one] { $n } kopya
       *[other] { $n } kopya
    } · { $size }
# For a screen reader. $when: "Вчера, 21:40"; $world: the world's name.
copies_all_view-tick-world = “{ $world }” dünyasının bütün kopyaları
copies_all_view-tick-copy = “{ $world }” dünyasının kopyası: { $when }
copies_all_view-folder-name = “{ $world }” dünyasının kopya dosyasını göster: { $when }
copies_all_view-back-name = “{ $world }” dünyasını kopyadan geri getir: { $when }
# Who made the copy, when it was the game itself.
copies_all_view-game = oyun
# Marks of a copy.
copies_all_view-newest = en yeni
copies_all_view-only = tek kopya
copies_all_view-before = { $mc } sürümüne geçişten önce
    .tip = Bu kopyayı oyun { $mc } sürümüne geçmeden önce yaptım. Bununla geçiş dünyayla birlikte geri alınabilir.
copies_all_view-broken = bozuk
# Simple Backups: a full copy and the changes since, in files of their own.
copies_all_view-more = Tam kopya ve ona { $n ->
        [one] { $n } ek
       *[other] { $n } ek
    }
copies_all_view-grows = Mod yeni kopyaları buna ekliyor, bu yüzden ancak bu modun bütün önceki kopyalarıyla birlikte silinebilir.
copies_all_view-sealed = Mod yeni kopyaları buna ekliyor, yanında da bu modun Modivi'nin okuyamadığı bir kopyası var. Bu yüzden bu silinemez.
copies_all_view-gone = Bu dünyalar artık oyunda yok
copies_all_view-gone-text = Onlardan geriye yalnızca kopyalar kaldı.
# $size: "3,1 ГБ".
copies_all_view-rest = Bu klasörlerdeki { $size } daha, dünya kopyası değil ya da Modivi'nin okuyamadığı kopyalar. Modivi onlara dokunmaz.

## The question before copies are deleted for good
copies_all_view-ask = { $n ->
        [one] { $n } dünya kopyası
       *[other] { $n } dünya kopyası
    } kalıcı olarak silinsin mi — { $size }?
copies_all_view-ask-one = “{ $world }” dünyasının kopyası kalıcı olarak silinsin mi — { $size }?
# All that is left of a world the game has no more. $n: how many copies go.
copies_all_view-ask-last = { $n ->
        [1] “{ $world }” dünyasının son kopyası kalıcı olarak silinsin mi?
       *[other] “{ $world }” dünyasının bütün kopyaları kalıcı olarak silinsin mi?
    }
copies_all_view-ask-text = { $n ->
        [1] Dünyanın kendisi değişmez. Ama silinen kopya geri getirilemez: “{ history-title }” bölümünde olmaz.
       *[other] Dünyaların kendisi değişmez. Ama silinen kopyalar geri getirilemez: “{ history-title }” bölümünde olmazlar.
    }
copies_all_view-ask-only = Bu dünyanın başka kopyası yok. Ona bir şey olursa geri getirecek bir şey kalmaz.
copies_all_view-ask-gone = Bu dünya artık oyunda yok
# $when: "3 марта, 19:12"; $size: of all the copies that go.
copies_all_view-ask-gone-text = { $n ->
        [1] Ondan geriye yalnızca { $when } tarihli kopya ({ $size }) kaldı. Silersen dünyayı geri getirecek bir şey kalmaz.
       *[other] Ondan geriye yalnızca bu kopyalar ({ $size }) kaldı. Silersen dünyayı geri getirecek bir şey kalmaz.
    }
# The same among copies of other worlds. $names: the worlds, each in quotes; $n: how many.
copies_all_view-ask-gone-many = { $n ->
        [1] { $names } dünyası artık oyunda yok. Kopyaları olmadan onu geri getirecek bir şey kalmaz.
       *[other] { $names } dünyaları artık oyunda yok. Kopyaları olmadan onları geri getirecek bir şey kalmaz.
    }
# A copy made before the game moved to version $mc. $when: when it was made, "20 декабря, 14:20".
copies_all_view-ask-before = “{ $world }” dünyasının kopyası ({ $when }) { $mc } sürümüne geçişten önce yapıldı. O olmadan oyunun kendisi geri getirilebilir, ama bu dünya getirilemez.
# This mod does not look whether its copies are still on the disk.
copies_all_view-ask-ftb3 = FTB Backups 3 silinen kopyaları oyundaki listesinde göstermeye devam eder, ama onlara dönülemez.
# A line of a world, and under it what stays.
copies_all_view-ask-row = { $world }: { $n ->
        [one] { $n } kopya
       *[other] { $n } kopya
    }
copies_all_view-ask-newest = En yenisi kalır: { $days ->
        [0] bugün, { $time }.
        [1] dün, { $time }.
       *[other] { $when }.
    }
# The newest one goes too, an older one stays.
copies_all_view-ask-older = Kalanların en yenisi: { $days ->
        [0] bugün, { $time }.
        [1] dün, { $time }.
       *[other] { $when }.
    }
copies_all_view-ask-nothing = Bu dünyanın hiç kopyası kalmaz.
