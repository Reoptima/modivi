update-note = { $beta ->
        [0] Modivi'nin yeni sürümü çıktı: { $version }
       *[other] Modivi'nin beta sürümü çıktı: { $version }
    }

update-note-open = Yenilikler
update-note-compact =
    { $note }
    { $button }

update-note-getting = Yeni Modivi indiriliyor… %{ $percent }

update-note-ready = Yeni Modivi indirildi ve kontrol edildi

update-window = { $beta ->
        [0] Modivi'nin yeni sürümü: { $version }
       *[other] Modivi'nin yeni beta sürümü: { $version }
    }

update-window-have = Şu an sende { $version } var.

update-kicker = { $beta ->
        [0] Sürüm { $version }
       *[other] Beta sürümü { $version }
    }

update-news-none = Burada neyin değiştiği yazmıyor.

update-go = Güncelle
    .tip = Yeni sürümü GitHub'dan indiririm, eksiksiz olduğunu kontrol ederim ve bunun yerine koyarım. Bu sürüm, yenisi açılana kadar saklanır.

update-later = Sonra

update-page = GitHub'daki sayfa
    .tip = Bu sürümü GitHub sitesinde aç

update-beta = Bu bir beta sürümü: neredeyse hazır ama hataları olabilir. Bir şey bozulursa önceki sürümü GitHub'dan indirebilirsin.

update-no-file = Burada senin sistemin için hazır bir dosya yok. Onu GitHub'daki sayfadan alabilirsin.

update-getting = { $total } içinden { $done } indirildi

update-cancel = { common-stop }

update-ready = Tamam: yeni sürüm yerinde ve kontrol edildi. Modivi şimdi yeniden başlatılsın mı?

update-ready-later = Şimdi olmazsa, Modivi'yi bir dahaki açışında yeni sürüm kendiliğinden açılır.

update-restart = Yeniden başlat
    .busy = Değişiklikler bitene kadar bekle

update-not-now = { update-later }

update-restarting = Yeni sürüm açılıyor…

update-failed = Güncellenemedi: { $error }

update-error-answer = GitHub anlamadığım bir şey yanıtladı

update-error-busy = GitHub beklemeni istiyor: şu an bu bilgisayardan çok fazla soru geliyor. Bir saat sonra yeniden dene

update-error-sums = bu sürümde dosyayı kontrol etmeye yarayan liste yok ve kontrol etmeden onu koymam

update-error-damaged = indirilen dosya GitHub'dakiyle uyuşmuyor: yolda bozulmuş. Hiçbir şeyi değiştirmedim

update-error-folder = Modivi'nin bulunduğu klasördeki dosyaları değiştirme iznim yok. Yeni sürümü GitHub'daki sayfadan indir ve bunun yerine koy

update-error-start = yeni sürüm açılmadı, bu yüzden eskisini geri koydum

update-error-start-file = yeni sürüm açılmadı. Eskisi burada: { $file }. Adından “.old” kısmını sil, yeniden çalışır

update-done = Modivi kendini güncelledi: artık sende { $version } sürümü var

update-news-kicker = { $version } sürümündeki yenilikler

update-news-title = Modivi'deki yenilikler

update-news-again = Bu yazıyı ayarlardan yeniden açabilirsin.

update-news-ok = Anladım

update-section = Modivi güncellemeleri

update-auto = Modivi'nin yeni sürümlerinden haberdar et

update-auto-hint = Günde bir kez GitHub'a yeni sürüm çıkıp çıkmadığını sorarım. Onu yalnızca sen “Güncelle”ye tıklarsan indiririm.

update-betas = Modivi'nin beta sürümlerini de öner
update-betas-hint = Betalar neredeyse hazırdır ama hataları olabilir. İşaret yoksa yalnızca kararlı sürümleri öneririm.
update-betas-stays = Daha yeni bir kararlı sürüm çıkana kadar Modivi bu beta sürümünde kalır.

update-version = { $beta ->
        [0] Sende { $version } sürümü var.
       *[other] Sende { $version } beta sürümü var.
    }

update-check = Şimdi kontrol et
    .tip = GitHub'a yeni bir sürüm olup olmadığını sor

update-found = { $beta ->
        [0] { $version } sürümü çıktı: yeniliklere bak
       *[other] { $version } beta sürümü çıktı: yeniliklere bak
    }

update-latest = Sende en yeni sürüm var.

update-latest-stable = Henüz daha yeni bir kararlı sürüm yok.

update-news-open = { $version } sürümündeki yenilikler

update-check-failed = Kontrol edilemedi: { $error }
