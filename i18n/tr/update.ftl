update-note = { $beta ->
        [0] Modivi'nin yeni sürümü çıktı: { $version }
       *[other] Modivi'nin beta sürümü çıktı: { $version }
    }

update-note-open = Yenilikler
update-note-compact =
    { $note }
    { $button }

update-note-getting = Modivi { $version } indiriliyor… %{ $percent }

update-note-ready = Modivi { $version } indirildi ve kontrol edildi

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

update-ready = Tamam: Modivi { $version } yerinde ve kontrol edildi. Şimdi yeniden başlatılsın mı?

update-ready-later = Şimdi olmazsa, Modivi'yi bir dahaki açışında bu sürüm kendiliğinden açılır.

update-restart = Yeniden başlat
    .busy = Değişiklikler bitene kadar bekle

update-not-now = { update-later }

update-restarting = Modivi { $version } açılıyor…

update-error-answer = GitHub anlamadığım bir şey yanıtladı

update-error-busy = GitHub beklemeni istiyor: şu an bu bilgisayardan çok fazla soru geliyor. Bir saat sonra yeniden dene

update-error-sums = bu sürümde dosyayı kontrol etmeye yarayan liste yok ve kontrol etmeden onu koymam

update-error-damaged = indirilen dosya GitHub'dakiyle uyuşmuyor: yolda bozulmuş. Hiçbir şeyi değiştirmedim

update-error-folder = Modivi'nin bulunduğu klasördeki dosyaları değiştirme iznim yok. İstediğin sürümü GitHub'daki sayfadan indir ve bunun yerine koy

update-error-start = indirilen sürüm açılmadı, bu yüzden sendekini geri koydum

update-error-start-file = indirilen sürüm açılmadı. Sendeki sürüm burada: { $file }. Adından “.old” kısmını sil, yeniden çalışır

update-done = Tamam: artık sende Modivi { $version } var

update-news-kicker = { $version } sürümündeki yenilikler

update-news-title = Modivi'deki yenilikler

update-news-again = Bu yazıyı ayarlardan yeniden açabilirsin.

update-news-ok = Anladım

update-back-title = Kararlı { $version } sürümüne dönülsün mü?
update-back-stays = Modlar, dünyalar, ayarlar ve kopyalar olduğu gibi kalır. “{ history-title }” bölümündeki her şey { $version } sürümünde de geri alınabilir.
update-back-not = Yalnızca beta sürümünde olan şeyler { $version } sürümünde yok. Onlarla yaptıkların kalır; o düğmeler ve sayfalar yeni bir kararlı sürüm çıkınca geri gelir.
update-back-queue = Önce sırada bekleyen değişiklikleri bitir ya da bırak: { $version } bunları anlamayabilir.
update-back-go = { $version } sürümüne dön
    .tip = Onu GitHub'dan indirir, sağlam olduğunu kontrol eder ve bunun yerine koyarım. Bu sürüm, diğeri açılana kadar saklanır.

update-section = Modivi güncellemeleri

update-auto = Modivi'nin yeni sürümlerinden haberdar et

update-auto-hint = Günde bir kez GitHub'a yeni sürüm çıkıp çıkmadığını sorarım. Onu yalnızca sen “Güncelle”ye tıklarsan indiririm.

update-betas = Modivi'nin beta sürümlerini de öner
update-betas-hint = Betalar neredeyse hazırdır ama hataları olabilir. İşaret yoksa yalnızca kararlı sürümleri öneririm.
update-betas-stays = Daha yeni bir kararlı sürüm çıkana kadar Modivi bu beta sürümünde kalır.
update-back = Kararlı { $version } sürümüne dön
    .tip = Önce neyin değişeceğini söyler, sonra sorarım
update-back-any = Kararlı sürüme dön

update-version = { $beta ->
        [0] Sende { $version } sürümü var.
       *[other] Sende { $version } beta sürümü var.
    }

# In the side menu (its name for a screen reader, and the tip) and at the end of «Ещё»: a button. $version: "0.1.1"; $beta: 1 for a beta.
update-line = { $beta ->
        [0] Modivi sürümü: { $version }
       *[other] Modivi sürümü: { $version } (beta)
    }
    .tip = “{ update-section }” bölümünü aç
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
