common-quote = “{ $text }”

common-list-sep = {", "}

common-close = Kapat

common-cancel = İptal

common-back = Geri

common-stop = Durdur
common-pause = Duraklat

common-beta = Beta
    .text = Bu bölüm yeni: çalışıyor ama hâlâ değişiyor ve hatalar olabilir.

# For a screen reader: the name of the list that picks the order of the rows (the lists, «Найти новое»).
common-sort = Sıralama
# Beside a mod in a list of what goes in («Игра тормозит?», «Подобрать моды»): opens its page in Modivi.
common-more = Daha fazla

common-memory-unknown = Bilgisayarda ne kadar bellek olduğu öğrenilemedi.
# The options of the installers of NeoForge and Forge ($loader), word for word. Forge's is only in English; NeoForge's speaks
# the system's language (`installer_*.xml` in neoforged/LegacyInstaller), older ones English. In the hint of the loader's
# site and in «Подобрать моды».
common-install-client = { $loader ->
        [NeoForge] “İstemci yükle” (“Install client”)
       *[other] “Install client”
    }
common-install-server = { $loader ->
        [NeoForge] “Sunucu yükle” (“Install server”)
       *[other] “Install server”
    }

common-group-off = Sende var ama kapalı — aç

common-close-game-first = Önce oyunu kapat: oyun kapanırken kendi ayarlarını yeniden yazar.
# A choice that follows the computer's own setting: the theme, the text size, the contrast mode, motion.
common-as-system = Bilgisayardaki gibi
# For a screen reader: a choice with its group, where groups have the same choices ("Размер текста: 150%").
common-pick = { $group }: { $choice }
common-ver-update = { $from } sürümünden { $to } sürümüne

common-bulk-all = Hepsini seç

common-bulk-picked = Seçilen: { $n }

common-bulk-clear = Seçimi kaldır

# Undo or delete a backup that is no longer there.
common-backup-missing = Bu yedek kullanılamıyor. Silinmiş veya değişiklik zaten geri alınmış olabilir.

# Gallery and mod screenshots.
common-picture = { $total } resimden { $n }. resim

# Shared action on two pages.
common-delete-forever = Kalıcı olarak sil

# Shared action on two pages.
common-check-again = Tekrar kontrol et
