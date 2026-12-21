# Texts of src/world/view3d/chest_loot.rs: what lies in a container the game has not filled yet.

## Before the question
chest_loot-ask = 中身を調べる
    .tip = 開けたときにゲームがするのと同じやり方で、Modivi が戦利品を計算します。
chest_loot-fair = フェアプレイでは、まだ開けられていない入れ物の中身を Modivi は教えません。地図の「フェアプレイ」ボタンでオフにできます。
# Suspicious sand or gravel.
chest_loot-unbrushed = まだ誰も掘り出していません。

## What the game will put there
chest_loot-sealed = まだ開けられていません。開けると、中身はこうなります。
chest_loot-brushed = ブラシで掘り出すと出てくるもの：
chest_loot-hover = 開けると中にあるもの：
# Under a thing the game will put there.
chest_loot-coming = 開けたときにここに入ります。
# What a screen reader says of it: $what, the thing.
chest_loot-will = 入る予定：{ $what }
chest_loot-nothing = 開けても空っぽです。
# The title's tip: $id, a loot table's name.
chest_loot-table = ルートテーブル：{ $id }
chest_loot-anyone = 誰が開けても同じです：プレイヤーでも、ホッパーでも、爆発でも。

## What may make the game's differ; $mods, mods' names, $n of them
chest_loot-luck = 幸運なしで計算しています。開ける人に「幸運」の効果があると、中身が変わります。
chest_loot-code = MOD { $mods } がここに独自のアイテムを追加することがあります。それはここには出ていません。その場合、ほかのアイテムは別のスロットに入ります。
chest_loot-code-any = 違うことがあります：{ $mods } はコードで戦利品を変えますが、どの入れ物かはファイルからはわかりません。
chest_loot-rule = 違うことがあります：テーブルに、Modivi の知らない MOD { $mods } のルールがあります。
# $tables, loot tables' names, $n of them.
chest_loot-old = ルートテーブル { $tables } は古いバージョン向けに書かれています。ゲームはルールの一部を飛ばし、Modivi も同じように計算します。
chest_loot-items = 違うことがあります：MOD のアイテムにどのエンチャントが付くかはその性質しだいで、それはファイルにはありません。
chest_loot-map = 地図がどこを指すかは、開けたときにゲームが決めます。合う場所が見つからなければ、地図は入りません。
chest_loot-biome = 違うことがあります：テーブルはバイオームを見ますが、この場所のバイオームを読めません。
chest_loot-opener = 違うことがあります：何が出るかは、誰が開けるかで変わります。
chest_loot-world = 違うことがあります：何が出るかは、開けたときの世界（天気、時間、構造物）で変わります。
chest_loot-odd = 違うことがあります：テーブルに、Modivi がゲームと違うやり方で数えるルールがあります。
chest_loot-lost = あと { $n } 個は入りきりません。ゲームはそれを入れません。
chest_loot-loose = ゲームがこれをどのスロットに並べるかは、前もってわかりません。MOD の入れ物はスロットの数が独自です。

## What is not known
chest_loot-seed = 中身は前もってわかりません。開けたときにゲームが選びます。
chest_loot-seed-brushed = 中身は前もってわかりません。掘り出したときにゲームが選びます。
chest_loot-version = Minecraft { $version } では、Modivi はまだ戦利品を前もって計算できません。
# $id, a loot table's name.
chest_loot-missing = ルートテーブル { $id } はゲームにも MOD にもありません。おそらく空のままです。
chest_loot-broken = ルートテーブル { $id } を Modivi は読めませんでした。中身はここではわかりません。
# $list, things' names.
chest_loot-could = 入っているかもしれないもの：{ $list }

## In finding (Ctrl+F): containers nobody opened yet, among the things found
# The last line of what was found, it asks to be told; $n, how many such containers there are.
chest_loot-find = ほかに開けられていない入れ物が { $n } 個：中身を調べる
# While what they hold is drawn.
chest_loot-find-drawing = 開けられていない入れ物 { $n } 個の中身を計算しています…
# A place of what was found; $name, the container.
chest_loot-place = { $name }（まだ開けられていない）
chest_loot-place-brushed = 怪しげな砂か砂利（まだ掘り出されていない）
# Beside such a place on its card, and first in the tip of its line among those found; why, on hovering.
chest_loot-differ = 違う場合があります
