# src/launcher/quiz.rs と quiz_view.rs のテキスト。説明はロシア語のファイルにあります。

quiz-title = Mod選び
quiz-about = いくつかの質問に答えると、Modiviがあなたの遊び方に合うModを選びます。入れるのは、まだないものだけです。
quiz-step = ステップ{ $n }/2：{ $name }
quiz-step-loader = ローダー
quiz-step-wishes = ゲームにほしいもの
quiz-next = 次へ

quiz-loader-question = どのModローダーを入れますか？
quiz-loader-about = ローダーはModを動かすものです。Modはそれぞれ自分のローダー用に作られているので、選んだローダーで入れられるModが決まります。
quiz-mod-first = 「{ $name }」にはModローダーが必要ですが、このゲームにはまだありません。ここでローダーを入れてから、「{ main-nav-catalog }」に戻ってModを入れてください。
quiz-recommended = おすすめ
quiz-count = ModrinthにあるMinecraft { $mc }用のMod：{ $count }。
quiz-count-most = ModrinthにあるMinecraft { $mc }用のModがいちばん多い：{ $count }。
quiz-site = { $site }のサイト
quiz-fabric-first = ゲームの新しいバージョンには、たいていいちばん早く出ます。リリース当日か、それより前です。
quiz-fabric-modivi = ModiviがFabric APIと一緒に自分で入れて、同じように外します。「{ history-title }」の1つの記録になります。
quiz-fabric-guide = 入れ方とModの探し方
quiz-neoforge-old = NeoForge用のModがいちばん多いのはMinecraft 1.21.1：{ $count }。
quiz-neoforge-big = テクノロジーや魔法の大きなModの多くは、NeoForgeとForge用に作られています。Create、Mekanism、Applied Energistics 2などです。ゲームの新しいバージョン用には、たいてい後から出ます。
quiz-neoforge-how = NeoForgeのサイトにある専用のインストーラーで入れます。入ったら、Modiviが気づいてこの質問に戻ります。
quiz-quilt = Fabricから分かれたローダーです。Fabric用のModのほとんどを動かせて、ModはFabric APIをここから使います。ローダーは2022年からベータ版です。Quiltは自分のライブラリQSLを2025年12月に終わりにしました。Modiviが自分で入れます。
quiz-forge = 2023年にNeoForgeが分かれた元のローダーです。おもに古いModパック用です。サイトにある専用のインストーラーで入れます。
quiz-forge-old = Forge用のModがいちばん多いのはMinecraft 1.20.1：{ $count }。
quiz-more-loaders = ほかのローダー2つ：QuiltとForge
quiz-no-numbers = それぞれのModの数は今はわかりません。Modrinthから応答がありませんでした。
quiz-loader-bar = ローダー：{ $loader }

quiz-with = ほかの人と遊びますか？
    .hint = シングルプレイだけなら、何も選ばないでください。
quiz-host = 友だち用の自分のワールド
    .text = ゲームの「LANに公開」ボタンのことです。友だちが近くのWi-Fiか、インターネットで入ってきます。
quiz-server = サーバーで
    .text = 「マルチプレイ」のサーバーです。Modによっては、サーバーにも入っているときだけ動きます。
quiz-what = 何を足しますか？
    .hint = いくつでも選べます。
quiz-faster = 速く
    .text = フレームレートが上がって、なめらかになります。
quiz-prettier = きれいに
    .text = シェーダー：光、影、水、空。
quiz-handier = べんりに
    .text = 地図、レシピ、ヒント、インベントリ。
quiz-new = ゲームに新しいもの
    .text = Mob、ブロック、冒険。ワールドがこれらのModに頼るようになります。

quiz-list = 入れるもの
quiz-group = { $wish }：{ $all }個中{ $n }個 — { $names }
# The same while the fold is open: its mods are shown under it.
quiz-group-open = { $wish }：{ $all }個中{ $n }個
quiz-group-none = { $wish }：入れるものはありません
quiz-looking = Minecraft { $mc }用に何が出ているか見ています…
quiz-looking-new = 合うゲームのバージョンと、そのために何が出ているか見ています…
quiz-other-game = Minecraft { $shown }には{ $loader }とFabric APIがそろっていないので、Minecraft { $mc }用に入れます。
quiz-failed = Modrinthに聞けませんでした：{ $error }
quiz-is-off = もう入っていますが、オフになっています。オンにします
quiz-taken = もう入っています：{ $name }
quiz-refused = 「{ $name }」と一緒に使えません
quiz-not-out = { $mc }用はまだありません
quiz-unasked = Modrinthで調べられませんでした
quiz-needs-shaders = Irisが必要です。ないとシェーダーは見えません
# Hover text of «Подробнее» beside a mod of the list: its page in Modivi. $name: the mod.
quiz-about-mod = 「{ $name }」とは：説明と画像
quiz-none-out = このセットのModは、{ $loader } { $mc }用にまだ出ていません。
quiz-speed-page = ほかにできること：「{ speed-title }」
quiz-already = もう入っています：{ $names }
quiz-who-host = あなただけ
    .tip = 友だちは入れなくて大丈夫。このModなしで入ってこられます。
quiz-who-all = みんなに必要
    .tip = 一緒に遊ぶ全員とサーバーに入っているときだけ動きます。
quiz-server-about = 速くするMod、地図、レシピのModは、どのサーバーでも入れます。新しいブロックのModは、サーバーと同じものが必要です。サーバーのチェックで確かめられます。
quiz-new-about = こういうModは何千もあるので、自分で選ぶほうがいいです。「{ main-nav-catalog }」には「{ ui-category-adventure }」「{ ui-category-mobs }」「{ ui-category-worldgen }」「{ ui-category-decoration }」の分類があります。
quiz-new-find = 「{ main-nav-catalog }」を開く
quiz-api = それからFabric API。Fabric用のModのほとんどが必要とする土台です。
# Fabric API in the list of the question before it goes in: the heading over it, and what it does.
quiz-api-group = 土台
quiz-api-row = Fabric用のModのほとんどが必要とします。これがないと、多くのModが起動しません。
quiz-nothing-asked = ゲームにほしいものを選んでください。

quiz-mod-iris = シェーダーを表示します。Sodiumと一緒に動きます。
quiz-mod-oculus = Forgeのゲームでシェーダーを表示します。
quiz-mod-complementary = シェーダー：やわらかい光、影、水、雲。すぐにオンになります。「{ pages-tab-shaders }」の一覧でオフにできます。
quiz-mod-lights = 手に持ったたいまつでもまわりが明るくなります。
quiz-mod-minimap = 画面のすみに小さな地図。
quiz-mod-worldmap = これまで行ったところすべての大きな地図。
quiz-mod-jei = すべてのアイテムのレシピ：何から何を作るか。
quiz-mod-jade = 画面の上にヒント：目の前のブロックや生き物が何か。
quiz-mod-appleskin = 食べ物でどれだけおなかがふくれるかを表示します。
quiz-mod-mousetweaks = インベントリのアイテムを、マウスとホイールで速く動かせます。
quiz-mod-zoomify = 望遠鏡のようにズーム。キー1つで。
quiz-mod-e4mc = ワールドにアドレスをつけて、友だちがインターネットから入れるようにします。ルーターの設定はいりません。接続はMod作者のサーバーを通ります。
quiz-mod-voice = あなたのワールドで遊ぶ人と声で話せます。近くのWi-FiでLANに公開したワールドで動きます。e4mcでは声は通りません。最初はチェックが入っていません。声で話したいときはチェックを入れてください。
quiz-server-jei = サーバーでは、JEIがサーバーにも入っているときだけレシピが見えます。
quiz-server-minimap = サーバーによっては、地図にほかのプレイヤーやMobを出すのがゆるされていません。

quiz-bar-first = まず{ $loader }を入れてください
quiz-by-hand = { $loader }のサイトからインストーラーをダウンロードして開き、{ common-install-client }を選んで決定してください。インストーラーは .jarファイルです。開かないときはパソコンにJavaがないので、Fabricを選ぶほうがかんたんです。ローダーが入ったら、Modiviが気づいてこの一覧を開きます。
quiz-pick-fabric = Fabricを選ぶ

quiz-bar = { $loader }とMinecraft { $mc }用のMod { $n }個
quiz-install = Modを{ $n }個入れる
    .tip = すべてが「{ history-title }」の1つの記録になって、同じように元に戻せます。
quiz-bar-none = 選んだものはもうすべて入っています
quiz-see-list = 一覧を見る

quiz-after = 入れたあと
    .catalog = ほかのModを探す
    .share = { sharing-title }
    .server = { server-title }

quiz-ask-safe = このセットのModは新しいブロックやアイテムを増やしません。なのでワールドはこれらに頼りません。どれもあとでオフにできます。気に入らないところがあれば、「{ history-title }」ですべて元に戻せます。

quiz-other-no-loader = このインスタンスにはModローダーがありません。ローダーは{ $launcher }が入れます。このインスタンスの設定か、Fabricの新しいインスタンスで入れてください。ローダーが入ったらここに戻ってください。ModiviがModを選びます。
quiz-has-loader = ローダー：{ $loader } { $version }、Minecraft { $mc }。
quiz-loader-there = ローダーは{ $launcher }のインスタンスの設定で変えます。

quiz-offer = もっとModを選びますか？
    .text = いくつかの質問に答えると、速さ、見た目、べんりさ、友だちと遊ぶためのModをModiviがすすめます。入れるのは、まだないものだけです。
    .later = 今はしない
    .never = もう聞かない

quiz-ask-new = Modで遊び始めますか？
# The question before a set goes into a game with mods: how many go in (Fabric API too). $n: how many.
quiz-ask-set = Modを{ $n }個入れますか？
quiz-ok = 入れる
quiz-ask-what = ModiviがMinecraft { $mc }用の{ $loader } { $version }を入れて、ランチャーに起動構成「{ $name }」を作ります。ランチャーでは自動で選ばれます。
quiz-ask-download = ゲーム{ $mc }そのものは、ランチャーで「{ starter-play }」を押したときにランチャーがダウンロードします。なので最初の起動はいつもより長くかかります。
quiz-ask-close = その前にMinecraftランチャーを閉じてください。開いたままのランチャーには新しい起動構成が見えません。
quiz-ask-open = Minecraftランチャーが今開いています。閉じてから「{ quiz-ok }」を押してください。
quiz-mod-menu = ゲームのメニューに、すべてのModとその設定が見られる「Mods」ボタンが増えます。
