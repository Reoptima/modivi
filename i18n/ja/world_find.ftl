# Texts of src/world_find.rs: finding things in a world.

## The field over the map and the list under it
world_find-search = 探す：アイテム、モブ、構造物、x z
# Over the list while nothing is typed.
world_find-tip = 探したいものか、場所を入力：120 −340
world_find-none = 見つかりませんでした
    .text = 別のことばか、場所を入れてみてください：120 −340
world_find-reading = ワールドをまだ読み込んでいます。あとでもっと見つかります
# The first line when a place is typed.
world_find-go = x { $x }、z { $z } へ移動
# A player or a mark in another dimension: $place is its name.
world_find-elsewhere = { $name } · { $place }
# A kind of structure and how many there are of it.
world_find-kind = { $name } ({ $n })
# A biome and how many chunks of it there are.
world_find-biome = { $name }（{ $n }チャンク）
# The sections of the list (their titles): the same as the lists beside the map.
world_find-group-players = { world_side-players }
world_find-group-marks = { world_side-marks }
world_find-group-structures = { world_side-structures }
world_find-group-biomes = { world_layers-colors-biome }

world_find-group-blocks = ブロック
world_find-blocks-all = ワールド全体
world_find-blocks-twin = 「{ $name }」も一緒に探します
world_find-blocks-tip = ワールド全体でブロックを探します：ゲームがすでに作ったこのディメンションのチャンクをすべて読み、どこにあるかを地図に示します。
world_find-blocks-more = ほかに { $n } 個：もっと詳しい言葉を入力してください
world_find-blocks-fair = フェアプレイではワールド全体のブロック探しはできません
    .tip = フェアプレイでは、プレイヤーが自分で見られたものだけを表示します。地図の「フェアプレイ」ボタンでオフにできます。

world_find-blocks-stop = { common-stop }
    .tip = 見つかったものは地図に残ります
world_find-blocks-tick = 選んで、ほかのものと一緒に探します（{ $keys }）
world_find-blocks-hint = — チェックをつけると（{ $keys }）、いくつかをまとめて探せます
world_find-blocks-find = 選んだものを探す（{ $n }）
    .tip = 選んだブロックをワールド全体で探します：すべての場所を、近い順にひとつのリストにします
world_find-blocks-most = 一度に探せるのは { $n } 個までです
world_find-said-block = { $name }、{ $on ->
        [yes] チェックあり
       *[other] チェックなし
    }。選んだ数：{ $n }

## The plate over the map: what is lit
# $what: a kind of structure or a biome with how many (world_find-kind, world_find-biome).
world_find-lit = 表示中：{ $what }
# $what: structure, biome or spawner; $player: yes when "nearest" counts from the player.
world_find-nearest = { $what ->
        [biome] いちばん近い場所
        [place] いちばん近い場所
        [spawner] いちばん近いもの
       *[other] いちばん近いもの
    }
    .tip = { $player ->
        [yes] プレイヤーにいちばん近いもの
       *[other] マップの真ん中にいちばん近いもの
    }
world_find-back = 前の場所
    .tip = { $player ->
        [yes] プレイヤーから少し近いもの
       *[other] 少し近いもの
    }
world_find-next = 次の場所
    .tip = { $player ->
        [yes] プレイヤーから少し遠いもの
       *[other] 少し遠いもの
    }
world_find-at = { $k } / { $n }
world_find-said = { $what } — { $k } / { $n }
world_find-round = いちばん遠い場所でした。いちばん近い場所に戻ります
    .back = いちばん近い場所でした。いちばん遠い場所に移ります
world_find-off = 表示をやめる

## Structures: their sections by where they come from, their variants
world_find-source-game = ゲームの構造物
# $name: a datapack's name (its folder or file).
world_find-source-pack = データパック「{ $name }」
world_find-source-unknown = Mod またはデータパックが見つかりません
    .tip = これらの構造物は、いまはゲームフォルダーにない Mod やデータパックからワールドに残ったものです。
# On hovering a structure whose name is made from its id.
world_find-from-id = Mod にこの構造物の名前がないので、ファイル上の名前から作りました。
# A section beside the map: its name and how many kinds are in it.
# The variant of a structure with nothing that tells it apart; a numbered one; one for the mountains.
world_find-variant-plain = 通常
world_find-variant-n = バリエーション { $n }
world_find-variant-mountain = 山
# A variant for a season ($season: summer, winter, autumn, spring).
world_find-variant-season = { $season ->
        [summer] 夏
        [winter] 冬
        [autumn] 秋
       *[spring] 春
    }
# A variant alone (lit, found): its kind and what tells it apart.
world_find-kind-variant = { $kind }：{ $variant }
# A structure in words on hovering it on the map and in its chunk's card: its name (with its variant) and its mod.
world_find-about = { $name } · { $source }
# The monster spawners as a line of the list, with how many.
world_find-spawners = { world_layers-layer-spawners } ({ $n })

## Structures beside the map
world_find-structures-tip = クリックすると、同じ種類をマップ上に全部表示します

world_find-things-reading = ワールドのチェストを読み込み中：{ $n }%
world_find-things-full = このワールドはアイテムがとても多いので、すべては表示されません
world_find-sells = 販売：{ $name }
world_find-buys = 買取：{ $name }
world_find-from = { $many ->
        [one] エメラルド{ $n }個
       *[other] エメラルド{ $n }個から
    }
world_find-xyz = x { $x }、z { $z }、高さ { $y }
world_find-away = { $n } ブロック先
world_find-spot-n = { $n }個 · { $at }
world_find-spot-price = エメラルド{ $n }個 · { $at }
world_find-then-mobs = 続いてモブが所持しているもの（近い順）
world_find-more-places = ほか{ $n }か所
world_find-more-kinds = ほか{ $n }件：言葉をもっと詳しく入力
world_find-ahead = 先を見る
    .tip = 次の村人が売るもの。ワールドのシード値から計算
world_find-ahead-line = { $work }、{ $level }、{ $n }番目 · { $price }

world_find-hidden = あと { $n } — ほかのMOD
world_find-show-all = ぜんぶ見せる
world_find-at-tip = @ とMODの名前で、そのMODの中だけをさがせます
world_find-funnel = { suggest-title }
world_find-funnel-of = MODの中だけをさがす：{ $name }
world_find-ticks = MODの中だけをさがす
    .text = 数：そのMODで見つかる数
world_find-only-mods = このMODだけ：
world_find-without-mods = このMODをのぞく：
world_find-unfilter = しぼりこみをやめる
world_find-unfilter-one = しぼりこみをやめる：{ $name }
world_find-no-mod = このワールドに「{ $name }」というMODはありません
world_find-mod-empty = このワールドには「{ $name }」のものがありません
