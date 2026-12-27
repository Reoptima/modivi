queue-more = Ayrıntılar
queue-go-on = Devam et
    .tip = Kalanı yaparım, yarım kalan indirmeleri durdukları yerden sürdürürüm.
queue-pause-tip = İşi durdururum: indirilenler kalır, istediğin an devam edebilirsin — indirmeler durdukları yerden sürer.
queue-line-reading = Oyunu kontrol ediyorum…
queue-line-pack = Mod paketinde ne olduğuna bakıyorum…
queue-line-getting = { $first } indiriliyor · { $mb }
queue-line-getting-two = { $first } ve { $second } indiriliyor · { $mb }
queue-line-getting-more = { $first } ve { $n } tane daha indiriliyor · { $mb }
queue-line-mb = { $got } / { $size }
queue-line-parts = parça parça
    .tip = “{ setup-parts }” açık: burada indirmeler duruyordu, bu yüzden dosyalar küçük parçalar hâlinde geliyor. Daha yavaş ama ulaşıyor. “{ setup-title }” içinden kapatabilirsin.
queue-line-doing = { $task }…
queue-line-checking = Nasıl olduğunu kontrol ediyorum…
queue-line-pausing = Duraklatılıyor…
queue-line-paused = Duraklatıldı: { $task }
queue-line-paused-mb = Duraklatıldı: { $task } · { $mb }
queue-line-game = Oyunu kapat, ben de bitireyim: { $task }
queue-line-launcher = Minecraft başlatıcısını kapat, ben de bitireyim: { $task }
queue-line-offline = İnternet gitti. Geri gelince kendim devam edeceğim
queue-line-more = sırada { $n } tane daha
queue-line-play = sonra oyunu açacağım
queue-line-done = Bitti: { $task }
queue-line-failed = Olmadı: { $n } / { $total }
queue-line-decide = { $n ->
    [1] Bir görev kararını bekliyor
   *[other] Kararını bekleyenler: { $n }
}
queue-title = İlerleme
queue-decide = Senin kararın
queue-now = Şimdi: { $task }
queue-now-paused = Duraklatıldı: { $task }
queue-cancel-rest = Kalanı iptal et
    .tip = Kurulmuş olanlar kalır, gerisini yapmam. “{ history-title }”nde geri alabilirsin.
queue-next = Sırada
queue-done = Bitti
queue-remove = Sıradan çıkar
queue-button-named = { $button }: “{ $task }”
queue-parts = Parça parça indir
queue-pace-finding = Bu ağa uygun parça boyutunu arıyorum.
queue-pace-small = Bu ağ uzun indirmeleri kesiyor, bu yüzden dosyalar küçük parçalar hâlinde geliyor. Daha yavaş ama geliyor.
queue-pace-few = Ağ, aynı anda çok parça gelince yavaşlıyor, bu yüzden daha az parça birlikte geliyor. Daha yavaş ama geliyor.
queue-pace-usual = Ağ her zamanki gibi çalışıyor: parçalar büyük, hız normal.
queue-undo = Geri al
queue-space = Disk alanı
queue-stopped = durduruldu
queue-stopped-left = durduruldu, { $n } değişiklik kaldı
queue-in-game = “{ $game }” içinde
queue-files-wait = ve { $n } dosya daha bekliyor
queue-steps = Yapıldı: { $done } / { $total }
queue-old-stay = Yeni sürümler gelene kadar eskiler kalır: oyun eskisi gibi çalışır.
# Under a task that left mods as they were for a problem found in their new files: puts them in with that problem.
queue-anyway = Yine de kur
    .tip = Bu sorun olsa da yeni dosyalar kurulur. Sonra hepsi geri alınabilir.
queue-hint = Daha fazla kurabilirsin: yenileri sıraya girer. Her şey “{ history-title }”nde geri alınabilir.
queue-paused-hint = Duraklatınca hiçbir şey kaybolmaz: indirilenler kalır, “{ queue-go-on }” kaldığı yerden sürer. Bu arada oynayabilirsin: eski sürümler yerinde.
queue-in-queue = Sırada
queue-getting-pct = İndiriliyor, %{ $pct }
queue-went = Bitti
queue-not-got = Olmadı
queue-close = Her şey henüz kurulmadı
queue-close-state = Yapıldı: { $done } / { $total }{ $more ->
    [0] .
   *[other] , sırada { $more } tane daha var.
}
queue-close-note = Şimdi kapatırsan bitenler kalır. Modivi'yi tekrar açınca kalanları kurmayı önerecek.
queue-close-beside = Yeni oyun henüz kopyalanmadı. Şimdi kapatırsan ortaya çıkmaz: sonra onu yeniden yanına kurman gerekir. Eski oyun değişmez.
queue-close-new = Yeni yükleme henüz başlatıcıda yok. Şimdi kapatırsan ortaya çıkmaz: mod paketini yeniden kurman gerekir.
queue-close-wait = Bekle
queue-close-now = Şimdi kapat
queue-left = Geçen sefer her şey kurulmadı
queue-left-note = { $n } değişiklik kaldı. Kalanları şimdi kurabilirsin.
queue-left-go = Kalanları kur
queue-left-no = Gerek yok
queue-left-unmade = “{ $name }” yüklemesi henüz yok: geçen sefer Modivi onu oluşturmadan kapatıldı.
queue-left-make = Kur
queue-task-in = { $task } (“{ $game }” için)
queue-line-in = { $what } (“{ $game }” için)
queue-line-stopped = Durduruldu: { $task }
queue-line-server = Sunucuyu durdur, ben de bitireyim: { $task }

queue-journal-error = Değişiklikler yapıldı ancak günlük her zamanki gibi kaydedilemedi. Yedeği “{ history-title }” bölümünde kontrol et.

queue-line-copying = “{ $world }” dünyası kopyalanıyor · { $mb }
queue-line-copying-first = { $task }: “{ $world }” kopyalanıyor · { $mb }
queue-line-putting = “{ $world }” dünyası geri getiriliyor · { $mb }
queue-copies-first = Yükleyiciyi ve modları ancak bütün kopyalar hazır olup denetlenince değiştirmeye başlarım.
queue-pause-copies = Hazır kopyalar kalır, yarım kalana sonra baştan başlarım.
queue-copies-beside = Eski oyun değişmez: ondan yalnızca kopya alıyorum.
queue-pause-beside = Kopyalananlar saklanmaz: sonra kopyalamaya baştan başlarım.
