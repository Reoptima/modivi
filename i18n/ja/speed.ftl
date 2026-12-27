# Texts of src/speed.rs: "the game is slow" — mods for speed, what gets in the way, how far the game draws.
# Mod names (Sodium, Lithium…) are names and stay as they are.

## The card in «Ещё» and the row on the first page
speed-tile = { speed-title }
    .text = 軽量化Mod、パソコンに合った描画距離、ゲームのメモリ。
speed-home = ゲームが重いですか？どのModで速くなるか、何を変えればいいか教えます。
    .button = ゲームを速くする

## The screen
speed-title = ゲームが重いですか？
speed-about = ゲームを速くするもの：軽量化Mod、じゃまをしているもの、ワールドをどこまで描くか、そしてゲームが使えるメモリ。

speed-trouble = じゃまをしているもの
# $with: Sodium, Embeddium, Iris or another mod that changes how the game draws.
speed-optifine = OptiFineと{ $with }は一緒に動きません：ゲームが起動しなかったり、もっと重くなったりします。{ $with }を残すのがおすすめです。
    .button = OptiFineをオフにする
# $first, $second: two mods that do the same job. .button switches the second off.
speed-twice = { $first }と{ $second }は同じことをして、おたがいにじゃまをします。1つで十分です。
    .button = { $second }をオフにする
# $name: the shader pack.
speed-shaders = シェーダー「{ $name }」がオンです。きれいですが、グラフィックボードにとっていちばん重いものです。重いときは外してみてください。
    .button = シェーダーをオフにする

speed-mods = 軽量化Mod
# $game: the game version and the loader ("26.3 — Fabric 0.20.1").
speed-mods-about = { $mac ->
        [yes] 有名なModだけです。
       *[other] 何百万人ものプレイヤーが使っている有名なModだけです。
    }{ $game }用があることをModrinthで確かめました。
speed-asking = { $game }用に何があるか、Modrinthで調べています…
speed-no-loader = ModはModローダー（FabricやNeoForgeなど）と一緒に入れます。このバージョンのゲームにはありません。
speed-offline = うまくいきませんでした：Modrinthに聞けませんでした。インターネットを確かめてください。
    .button = もう一度
speed-all-set = 速さに大事なものは、もうすべて入っています。
# $names: the mods for speed that are here.
speed-already = もう入っています：{ $names }
speed-install = 入れる
    .tip = 必要なものと一緒にModrinthからダウンロードします。「{ history-title }」で外せます。
speed-turn-on = オンにする
    .tip = もう入っていて、オフになっているだけです。オンにします。
# $n: how many mods.
speed-install-all = すべて入れる：{ $n }
    .tip = 必要なものと一緒にModrinthからダウンロードします。「{ history-title }」のボタン1つですべて元に戻せます。

# What each mod does.
speed-mod-sodium = ワールドをずっと速く描きます。たいていいちばんフレームレートが上がります。
speed-mod-embeddium = ワールドをずっと速く描きます。ForgeとNeoForge用のSodiumです。
speed-mod-lithium = ワールドそのものを速くします：Mob、仕掛け、物理。ゲームの中身は何も変わりません。
speed-mod-canary = ワールドそのものを速くします：Mob、仕掛け、物理。Forge用のLithiumです。
speed-mod-ferritecore = ゲームに必要なメモリが減ります。
speed-mod-modernfix = ゲームの起動が速くなり、メモリも少なくてすみます。
speed-mod-immediatelyfast = 画面やメニューの文字、アイコン、アイテムを速く描きます。
speed-mod-entityculling = 壁の向こうで見えないMobやチェストを描きません。
speed-mod-moreculling = どうせ見えないブロックの面を描きません。たとえば葉っぱの中など。
speed-mod-dynamicfps = ゲームを最小化したり別のウィンドウにいたりするとき、パソコンにほとんど負担をかけません。
speed-mod-badoptimizations = 空や光、手に持った地図などの、むだな計算を減らします。
speed-mod-c2me = ワールドの新しい場所を速く作って読み込みます。
speed-mod-scalablelux = 光の計算が速くなり、ワールドの読み込みも速くなります。
speed-mod-slipstream = できあがった画面を、Macのディスプレイに速く出します。
speed-mod-gla = Appleの古いOpenGL 4.1の代わりに、OpenGL 4.6をゲームで使えるようにします。難しいシェーダーやVoxyのようなModに必要です。コードの一部は公開されていません。

## How far the game draws. The game itself calls these «Прорисовка» and «Симуляция».
speed-distance = 描画距離
# $render, $sim: chunks now.
speed-distance-now = 今：描画距離{ $render }チャンク、演算距離{ $sim }チャンク
speed-distance-about = 描画距離は、ワールドがどこまで見えるかです。演算距離は、まわりのワールドがどこまで動いているか：植物が育ち、Mobが歩きます。小さいほどパソコンが楽になります。
# $gb: the computer's memory. $render, $sim: what fits it.
speed-distance-pc = このパソコンのメモリは{ $gb } GBです。描画距離{ $render }と演算距離{ $sim }なら無理がありません。
# After speed-distance-pc, when one of the two is set lower than fits already: the button leaves it so. $what: "render"
# (the render distance) or "sim" (the simulation distance).
speed-distance-lower = { $what ->
        [render] 描画距離はすでにそれより短いので、Modiviは長くしません。
       *[sim] 演算距離はすでにそれより短いので、Modiviは長くしません。
    }
speed-distance-ok = メモリ{ $gb } GBのパソコンにちょうどいい設定です。
speed-distance-set = { $render }と{ $sim }にする
    .tip = 霧が近くなりますが、ゲームは速くなります。「{ history-title }」で元に戻せます。
## The game's memory: when more of it helps. The choice itself is the one of «Настройки».
speed-memory-about = メモリが足りないと、ゲームがカクカク止まったり落ちたりします。そのときは増やしてください。足りていれば、増やしても速くはなりません。{ setup-memory-hint }
speed-no-file = ゲームにはまだ自分の設定がありません。一度起動すると、ここで距離を変えられます。
speed-next-start = 変更は、次にゲームを起動したときに反映されます。どれも「{ history-title }」で元に戻せます。
