ui-tag-beta = {" "}(beta)

ui-tag-alpha = {" "}(alfa)

ui-key-command = { $os ->
    [macos] Cmd
   *[other] Ctrl
}
ui-key-shift = Shift

ui-short-list = { $names } ve { $rest } tane daha
# For a screen reader: a tab or a row of the side menu with the number it shows ("Моды, 101").
ui-tab-count = { $label }, { $n }
# The same for a tab where something can be updated, and its hint. $ups: how many.
ui-tab-ups = { $label }, { $n }, güncellemeler: { $ups }
# For a screen reader, on a button that comes on by itself after a wait. $n: the seconds.
ui-wait-button = { $n } saniye sonra kullanılabilir
ui-wait-ok = { $ok } ({ $n })
ui-wait-early = { $n } saniye daha bekle: üzerindeki çizgi dolunca düğme çalışır.
ui-waiting = Biraz bekle
# A text size in per cent, on its chip (the settings, «Специальные возможности»).
ui-text-step = %{ $n }
ui-back-keys = Alt + sol ok tuşlarına ya da farenin yanındaki “geri” düğmesine de basabilirsin.

ui-failed-start = Olmadı

ui-category-adventure = Macera

ui-category-cursed = Tuhaf

ui-category-decoration = Dekor

ui-category-economy = Ekonomi

ui-category-equipment = Ekipman

ui-category-food = Yiyecek

ui-category-game-mechanics = Oyun mekanikleri

ui-category-library = Kütüphaneler

ui-category-magic = Büyü

ui-category-management = Yönetim

ui-category-minigame = Mini oyunlar

ui-category-mobs = Canlılar

ui-category-optimization = Optimizasyon

ui-category-social = Sosyal

ui-category-storage = Depolama

ui-category-technology = Teknoloji

ui-category-transportation = Ulaşım

ui-category-utility = Yardımcı araçlar

ui-category-worldgen = Dünya oluşturma

ui-sides-both-optional = oyunda; sunucuda isteğe bağlı

ui-sides-both = hem oyunda hem sunucuda

ui-sides-client = sadece oyunda: [istemci modu](term-client-mod)

ui-sides-server = sadece sunucuda: [sunucu modu](term-server-mod)

ui-sides-client-plain = sadece oyunda

ui-sides-server-plain = sadece sunucuda

ui-count-millions = { $whole },{ $tenth } mn

ui-count-thousands = { $n } bin
ui-thousands = {"."}

ui-size-gb = { $whole },{ $tenth } GB

ui-size-mb = { $n } MB

ui-size-kb = { $n } KB

ui-day = { $day } { $month ->
        [1] Ocak
        [2] Şubat
        [3] Mart
        [4] Nisan
        [5] Mayıs
        [6] Haziran
        [7] Temmuz
        [8] Ağustos
        [9] Eylül
        [10] Ekim
        [11] Kasım
        [12] Aralık
       *[other] {""}
    }

ui-ago-now = az önce

ui-ago-minutes = { $n } dakika önce

ui-ago-hours = { $n } saat önce

ui-ago-days = { $n } gün önce

ui-files = { $n } dosya

ui-size-mb-tenths = { $whole },{ $tenth } MB
ui-retry = Tekrar dene
ui-details = Ayrıntılar
ui-copy = Kopyala

ui-wait-skip = Artık bekleme
    .tip = Düğme hemen çalışır, soru yine sorulur. Beklemeyi “{ setup-title }” içinden yeniden açabilirsin.
