# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = Erişilebilirlik
access-about = Modivi'nin metni, renkleri ve hareketi nasıl gösterdiği. “{ common-as-system }”, bilgisayarın kendi ayarlarına uyar.

## The choices of a part ({ common-as-system } comes first)
access-on = Açık
access-off = Kapalı
# «Меньше движения»: always less motion, or never.
access-always = Her zaman
access-never = Hiçbir zaman

## The parts of the section
access-contrast = Yüksek karşıtlık modu
    .text = Net renkler: metin, kenarlar ve simgeler daha iyi görünür.
# Under a part's choices, when the system has it on now.
access-contrast-system = Sistemde şu an yüksek karşıtlık açık.
access-text = Metin boyutu
    .text = Penceredeki her şey büyür: metin, düğmeler, simgeler.
    .keys = Tuşlar da değiştirir: { $key } ile artı veya eksi; { $key } ve 0 sistemdeki boyuta döner.
# $n: the system's text size in per cent.
access-text-system = Sistemdeki metin normalden büyük: %{ $n }.
access-calm = Daha az hareket
    .text = Pencereler ve listeler yumuşak hareket olmadan hemen görünür.
access-calm-system = Sistemde şu an animasyon efektleri kapalı.
access-calm-playful = “{ setup-title }” bölümündeki eğlenceli animasyonları da kapatır.
access-messages = Mesajlar
    .text = Pencerenin altında, yapılanı söyleyen bir mesaj ve “{ windows-undo }” düğmesi çıkar.
access-stay = Mesajlar kendiliğinden kaybolmasın
    .tip = Mesaj, “{ windows-toast-hide }” düğmesine basana kadar kalır.
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = Sistem bildirimleri kadar göster: { $n } saniye
access-reader = Ekran okuyucular
access-reader-windows = Modivi ekran okuyucularla çalışır: NVDA, JAWS, Ekran Okuyucusu.
access-reader-mac = Modivi, VoiceOver ekran okuyucusuyla çalışır.
access-reader-linux = Modivi, Orca ekran okuyucusuyla çalışır.
access-reader-on = Şu an bir ekran okuyucu çalışıyor.

## The welcome, shown once when the system has something of it on
access-welcome-lead = Sistemde açık olanlar:
# The tick under each thing the system has on.
access-welcome-use = Modivi'de kullan
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Modivi'de kullan: { $what }
# $n: the system's text size in per cent.
access-welcome-text = { access-text }: %{ $n }
# $n: seconds.
access-welcome-notices = Bildirimler daha uzun kalıyor: { $n } saniye
    .text = Modivi'nin mesajları da daha uzun kalacak.
access-welcome-reader = Bir ekran okuyucu çalışıyor
access-welcome-later = Bunların hepsini sonra değiştirebilirsin: “{ main-nav-more }” → “{ access-title }”
access-welcome-go = Devam
