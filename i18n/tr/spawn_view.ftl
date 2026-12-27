# Texts of src/world/spawn_view.rs: the layer «Где могут появиться монстры» in the layers' panel and under the pointer in 3D.

## The layers' panel
spawn_view-layer = Canavarların doğabileceği yerler
    .tip = Oyunun canavar doğurabileceği yerler: uygun bir zemin, iki blok yükseklik ve karanlık. Işık, dünyanın son kaydedildiği andaki gibidir.
spawn_view-always = Her zaman: orası gündüz de karanlık
spawn_view-night = Yalnızca gece ve fırtınada
    .tip = Yüzeyde bu neredeyse bütün arazidir. İşareti kaldırırsan mağaralar ve karanlık köşeler kalır.
spawn_view-nether = Buraya bir canavar sığar
spawn_view-end = Burada bir enderman doğabilir
spawn_view-nether-words = Nether'da ışık neredeyse engel olmaz. Zombileşmiş piglinler, ghastlar, magma küpleri, piglinler ve hoglinler lavın ve meşalelerin yanında da doğar. İskeletler, wither iskeletleri ve endermanlar yalnızca blok ışığının 7 ya da daha az olduğu yerlerde.
spawn_view-unknown-dim = Modivi bu boyutun kurallarını bilmiyor: normal dünyadaki gibi gösteriliyor.
spawn_view-peaceful = Bu dünyada şu an canavar doğmuyor: zorluk Barışçıl. Doğacakları yerler işaretli.
spawn_view-off = Bu dünyada şu an canavar doğmuyor: oyun kuralları böyle. Doğacakları yerler işaretli.
spawn_view-old = Oyunun eski bir sürümünden bir dünya: o sürümde canavarlar 7'ye kadar zayıf blok ışığında da doğardı.
spawn_view-saved-minutes = { $n ->
        [0] Işık, dünyanın az önce kaydedildiği andaki gibi
       *[other] Işık, dünyanın { $n } dakika önce kaydedildiği andaki gibi
    }
spawn_view-saved-hours = Işık, dünyanın { $n } saat önce kaydedildiği andaki gibi
spawn_view-saved-days = Işık, dünyanın { $n } gün önce kaydedildiği andaki gibi
spawn_view-game-open = Oyun açık: dünyayı 5 dakikada bir kaydediyor.
    .server = Sunucu çalışıyor: dünyayı 5 dakikada bir kaydediyor.
spawn_view-unlit = { $n } [chunk](term-chunk) içinde ışık hesaplanmadı: orada hiçbir şey işaretli değil. Oyun, biri yaklaşınca hesaplar.
spawn_view-why = [Burası neden işaretli değil](term-no-spawn)

## Under the pointer in 3D
spawn_view-here-always = Canavarlar: her zaman
spawn_view-here-night = Canavarlar: yalnızca gece
spawn_view-here-nether = { spawn_view-nether }
spawn_view-here-end = { spawn_view-end }
spawn_view-closer = Katmanı görmek için haritayı yakınlaştır.
spawn_view-fair-cut = Adil oyunda katman yalnızca kesit olmadan görünür: kesit, oyuncuların henüz gitmediği mağaraları gösterirdi.
