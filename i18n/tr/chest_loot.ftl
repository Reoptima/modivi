# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = İçinde ne olduğunu öğren
    .tip = Modivi ganimeti, açıldığında oyunun yapacağı gibi hesaplar.
chest_loot-fair = Adil oyunda Modivi açılmamış kaplarda ne olduğunu söylemez. Adil oyun, haritadaki “Adil oyun” düğmesiyle kapatılır.
# Suspicious sand or gravel.
chest_loot-unbrushed = Henüz kimse kazmadı.

## What the game will put there
chest_loot-sealed = Henüz açılmadı. Açıldığında içinde bunlar olacak.
chest_loot-brushed = Fırçayla kazınınca çıkacak:
chest_loot-hover = Açıldığında içinde olacak:
# Under a thing the game will put there.
chest_loot-coming = Açıldığında burada belirecek.
# What a screen reader says of it: $what, the thing.
chest_loot-will = Olacak: { $what }
chest_loot-nothing = Açıldığında boş olacak.
# The title's tip: $id, a loot table's name.
chest_loot-table = Ganimet tablosu: { $id }
chest_loot-anyone = Kimin açtığı fark etmez: oyuncu, huni ya da patlama.

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = Şanssız hesaplandı. Açanda “Şans” etkisi olursa başka şey çıkar.
chest_loot-code = { $mods } modu buraya kendi eşyalarını ekleyebilir: burada görünmüyorlar ve o zaman geri kalanlar başka yuvalara düşer.
chest_loot-code-any = Farklı olabilir: { $mods } ganimeti koduyla değiştiriyor, hangi kaplarda olduğu dosyalardan anlaşılmaz.
chest_loot-rule = Farklı olabilir: tabloda Modivi'nin bilmediği { $mods } modunun kuralı var.
# $tables, loot tables' names, $n of them.
chest_loot-old = { $tables } ganimet tablosu eski sürümler için yazılmış: oyun kurallarının bir kısmını atlar, Modivi de aynı şekilde hesaplar.
chest_loot-items = Farklı olabilir: bir mod eşyasına hangi büyülerin geleceği onun özelliklerine bağlı ve bunlar dosyalarda yok.
chest_loot-map = Haritanın nereye götüreceğine oyun açılınca karar verir. Uygun bir yer bulamazsa harita olmaz.
chest_loot-biome = Farklı olabilir: tablo biyoma bakıyor ve bu yerin biyomu okunamıyor.
chest_loot-opener = Farklı olabilir: ne çıkacağı kimin açtığına bağlı.
chest_loot-world = Farklı olabilir: ne çıkacağı, açıldığı andaki dünyaya bağlı: havaya, zamana, yapılara.
chest_loot-odd = Farklı olabilir: tabloda Modivi'nin oyundan farklı hesapladığı bir kural var.
chest_loot-lost = { $n } eşya daha sığmayacak: oyun onları koymaz.
chest_loot-loose = Oyunun bunları yuvalara nasıl dağıtacağı önceden bilinemez: bir modun kabının kendi yuva sayısı var.

## What is not known
chest_loot-seed = İçinde ne olduğu önceden bilinemez: oyun bunu açılınca seçer.
chest_loot-seed-brushed = İçinde ne olduğu önceden bilinemez: oyun bunu kazınınca seçer.
chest_loot-version = Minecraft { $version } için Modivi ganimeti henüz önceden hesaplayamıyor.
# $id, a loot table's name.
chest_loot-missing = { $id } ganimet tablosu ne oyunda ne de modlarda var: büyük ihtimalle boş kalacak.
chest_loot-broken = Modivi { $id } ganimet tablosunu okuyamadı: içinde ne olduğu burada bilinemez.
# $list, things' names.
chest_loot-could = Şunlar çıkabilir: { $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = { $n } açılmamış kap daha: içinde ne olduğunu öğren
# While what they hold is drawn.
chest_loot-find-drawing = { $n } açılmamış kapta ne olduğu hesaplanıyor…
# A place of what was found; $name, the container.
chest_loot-place = { $name }, henüz açılmadı
chest_loot-place-brushed = Şüpheli kum ya da çakıl, henüz kazılmadı
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = Farklı olabilir
