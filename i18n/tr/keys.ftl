# Texts of src/keys.rs: two actions of the game or of mods on one key, and giving one of them another key.
# The names of actions and keys come from the game's and the mods' own language files.

## The card in «Ещё» and on the first page
keys-tile = { keys-title }
    .text = Bir tuşta birden çok eylemin olduğu yerler ve nasıl ayrılır.
# On the first page. $n: how many keys have several actions that get in each other's way.
# .text: $key: the key ("R", "Boşluk"); $first, $second: two of its actions, as the game names them.
keys-home = { $n ->
        [one] Bir tuş aynı anda birkaç iş yapıyor
       *[other] { $n } tuş aynı anda birkaç iş yapıyor
    }
    .text = Örneğin { $key }: “{ $first }” ve “{ $second }”. Oyunda basınca ikisi birden olur.
    .button = Tuşları değiştir

## The screen
keys-title = Tuşlar
keys-about = Burada bir tuşta birkaç eylemin nerede olduğu görünür. Oyunda öyle bir tuşa basınca hepsi birden olur.
keys-reading = Oyunun ayarları okunuyor…
keys-no-file = Oyunun henüz kendi ayarları yok. Bir kez aç, tuşları burada görünsün.
keys-all-good = Tüm tuşlar ayrı
    .text = Hiçbir tuşta aynı anda iki eylem yok.
# A caption over the cards. $n: how many keys.
keys-real = Birbirini engelliyor · { $n }
# Over a card, next to the key. $n: how many actions are on it (2 or more).
keys-clash = Aynı anda { $n } eylem
# Whose an action is, when it is the game's own (else the mod's name is shown).
keys-whose-game = oyun
# An action and whose it is, in a list.
keys-action-of = “{ $action }” ({ $whose })
# A key held with Shift, Ctrl or Alt (Forge and NeoForge). $modifier: "Shift"; $key: "J".
keys-with = { $modifier } + { $key }
# A mouse button without a name in the game's files. $n: its number.
keys-mouse = Fare tuşu { $n }
keys-change-button = Başka tuş
    .tip = Bu eylem için başka bir tuş seç
# The folded list of keys that are shared on purpose. $n: how many.
keys-calm = Bunlar da aynı tuşta ama sorun değil · { $n }
    .text = Bu bilerek yapılmış. Bir şey değiştirmeye gerek yok.
keys-calm-game = Oyunun kendisi böyle çalışır: F3 hata ayıklama ekranını açar, başka tuşlarla birlikte daha pek çok şey yapar.
keys-calm-sometimes = Bunlardan biri yalnızca Yaratıcı ya da Seyirci modunda çalışır, bu yüzden nadiren birbirini engellerler.
keys-calm-held = Bu bir yardımcı tuş: mod onu bilerek, eğilirken ya da koşarken parmağının zaten durduğu yere koymuş.
keys-calm-one-mod = İki eylem de aynı moddan: yapımcısı böyle düşünmüş. Genelde biri menüde, öbürü dünyada çalışır.
keys-calm-gone = Biri şu an kapalı ya da kaldırılmış bir moddan. Oyun, onsuz bir dahaki açılışta bu tuşu kendiliğinden unutur.
# The names of the game's own menus, as the game shows them.
keys-where = Oyunun içinde burası “Ayarlar...” → “Kontroller...” → “Tuş Atamaları...”. Burada değiştirdiğini oyun bir sonraki açılışında kullanır.

## The window for a new key
# $action: the action, as the game names it. .of: with whose it is ($whose: "oyun" or the mod's name).
keys-change = “{ $action }” için yeni tuş
    .of = “{ $action }” ({ $whose }) için yeni tuş
    .text = Klavyede bir tuşa bas. Fare tuşu da olur: ortadaki ya da yandaki. Esc ile vazgeç.
keys-change-waiting = Bir tuşa basmanı bekliyorum…
keys-change-same = Bu, şu anki tuşun ta kendisi.
keys-change-free = Bu tuş boş.
# $n: how many actions already have the key. $names: them, each in quotes.
keys-change-taken = { $n ->
        [one] Bu tuş zaten kullanılıyor: { $names }. Oyunda basınca ikisi birden olur.
       *[other] Bu tuş zaten kullanılıyor: { $names }. Oyunda basınca hepsi birden olur.
    }
keys-change-free-keys = Boş tuşlar:
keys-change-keypad = Sayı tuş takımında mı bastın? O zaman bunu seç:
keys-change-ok = Ata
keys-change-none = Tuşsuz
    .tip = Bu eylemden tuşu tamamen kaldır. “{ history-title }”nden geri getirilebilir.
