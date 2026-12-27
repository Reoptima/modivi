# Texts of src/world/recap: «Итоги мира», a picture of a world to keep or to show to friends: a view of the world, its name,
# numbers and achievements. It opens from the tab «Достижения» of the world's window.

# The window's title, and the small line over the world's name on the picture.
recap-title = Dünyanın özeti
# Under the title. $world: the world's name; $player: whose picture it is.
recap-whose = { $world }, { $player }

## On the picture

# $name: the player; $when: a day ("26 декабря 2026 г.") or recap-days.
recap-by = { $name }, { $when }
# $from: the day the player came to the world, $to: the day they last played.
recap-days = { $same ->
        [yes] { $from } – { $to } { $year }
       *[no] { $from } { $since } – { $to } { $year }
    }
# Beside the number, which stands before these words. $mods: yes, some are of mods.
recap-done = { $mods ->
        [yes] gelişim (modlar dahil)
       *[no] gelişim
    }

## The numbers

# A row of the list; the number stands at its end ("Добыто блоков   61 240"). $what: which number; $unit: for the time,
# hours or minutes.
recap-number = { $what ->
        [time] { $unit ->
            [minutes] Dünyada geçen dakika
           *[hours] Dünyada geçen saat
        }
        [way] Alınan yol
        [foot] Yürüyerek
        [swum] Yüzerek
        [elytra] Elitrayla
        [horse] At üstünde
        [boat] Tekneyle
        [rail] Vagonla
        [mined] Kazılan blok
        [diamonds] Kazılan elmas cevheri
        [mobs] Alt edilen canlı
        [deaths] Ölüm
        [jumps] Zıplama
        [bred] Çiftleştirilen hayvan
        [fish] Yakalanan balık
        [trades] Köylülerle ticaret
       *[slept] Yatakta geçen gece
    }
# At the end of the row. $n: a number as it is written.
recap-km = { $n } km
recap-m = { $n } m
# On the picture the number is big, and these words are under it: "142", under it "часа в мире". $unit: km or m for a way
# gone, hours or minutes for the time.
recap-under = { $what ->
        [time] { $unit ->
            [minutes] dakika bu dünyada
           *[hours] saat bu dünyada
        }
        [way] { $unit ->
            [km] km yol
           *[m] m yol
        }
        [foot] { $unit ->
            [km] km yürüyerek
           *[m] m yürüyerek
        }
        [swum] { $unit ->
            [km] km yüzerek
           *[m] m yüzerek
        }
        [elytra] { $unit ->
            [km] km elitrayla
           *[m] m elitrayla
        }
        [horse] { $unit ->
            [km] km at üstünde
           *[m] m at üstünde
        }
        [boat] { $unit ->
            [km] km tekneyle
           *[m] m tekneyle
        }
        [rail] { $unit ->
            [km] km vagonla
           *[m] m vagonla
        }
        [mined] blok kazıldı
        [diamonds] elmas cevheri kazıldı
        [mobs] canlı alt edildi
        [deaths] ölüm
        [jumps] zıplama
        [bred] hayvan çiftleştirildi
        [fish] balık yakalandı
        [trades] kez köylülerle ticaret
       *[slept] gece yatakta
    }

## The window: what is on the picture

recap-numbers = Sayılar
recap-numbers-none = Oyun bu oyuncu için henüz bir şey saymadı. Sayılar dünyadaki ilk dakikalardan sonra görünür.
recap-feats-none = Bu oyuncunun henüz gelişimi yok.
# Over the list. $most: no more find room on the picture.
recap-picked = { $most } içinden { $n } seçildi
recap-picked-all = { $most } içinden { $most } seçildi, daha fazlası sığmaz
# Under an achievement's name. $day: "19 ноября"; $mod: whose it is.
recap-feat-from = { $day } · { $mod }

## The window: the background

recap-back = Arka plan
# The places Modivi offers, and under each a few words on what it is.
recap-place = { $place ->
        [home] Ev
        [start] Doğma noktası
        [loved] En sevilen yer
        [last] Son yer
       *[map] Harita
    }
# $you: yes, the picture is of the player whose world it is; no, of another who played here.
recap-place-about = { $place ->
        [home] { $you ->
            [yes] yatağının yanı
           *[no] oyuncunun yatağının yanı
        }
        [start] dünyanın başladığı yer
        [last] { $you ->
            [yes] dünyadan çıktığın yer
           *[no] oyuncunun dünyadan çıktığı yer
        }
        [map-home] yukarıdan, evin çevresi
       *[map] yukarıdan
    }
# The place where most time was spent. $alone: yes, only one player has been in this world; no, several, and the time is of
# them all.
recap-loved-about = { $alone ->
        [yes] en uzun kaldığın yer
       *[no] en çok zaman geçirilen yer
    }
recap-own = Manzara seç…
recap-own-about = dünyayı aç ve bir manzara bul
recap-shot = Ekran görüntüsü…
recap-shot-about = oyunda alınan (F2)
# The same place from another side.
recap-other = Başka açı
# The hour on the picture: a button with a menu.
recap-hour = { $hour ->
        [dawn] Gün doğumu
        [day] Gündüz
        [dusk] Gün batımı
       *[night] Gece
    }
# For a screen reader: the button above.
recap-hour-is = Günün saati: { $hour }
recap-looking = Güzel bir manzara aranıyor…
recap-drawing = Manzara çiziliyor…
recap-no-3d = Ekran kartı bu dünyayı 3D çizemiyor; arka plan harita ya da bir ekran görüntüsü olabilir.
# The snapshot chosen could not be taken. $error: why.
recap-shot-bad = Bu ekran görüntüsü açılamadı: { $error }
recap-shot-kind = bu bir PNG ya da JPG resmi değil
recap-shot-big = resim çok büyük
# The title of the system's window that picks a file.
recap-shot-pick = Ekran görüntüsü

## Finding a view oneself, in the world's 3D map

recap-own-hint = Beğendiğin bir manzara bul. Resme çerçevenin içindekiler girecek.
recap-own-take = Bu manzarayı kullan
recap-own-leave = Seçmeden dön

## Done with it

recap-copy = Kopyala
recap-copied = Resim kopyalandı: bir sohbete yapıştırabilirsin.
recap-save = Resmi kaydet
# $file: the picture's name.
recap-saved = Resim “İndirilenler” klasöründe: { $file }
recap-save-failed = Resim kaydedilemedi: { $error }
recap-show = Klasörde göster
# For a screen reader: the picture. $what: all that is written on it.
recap-picture = Resim. { $what }
# The file's name after the world's: "Путешествие — Итоги мира.png".
recap-file = Dünyanın özeti
