crash-what-block = ブロック

crash-what-mob = Mob

crash-what-item = アイテム

crash-what-picture = 画像

crash-when = { $month }月{ $day }日 { $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = パソコンの[メモリ](term-ram)が足りなくなって、[Java](term-java)が止まりました。ゲームの前に、ブラウザーなどの重いプログラムをとじてください。

crash-pc-memory-too-much = パソコンの[メモリ](term-ram)が足りなくなって、[Java](term-java)が止まりました。ゲームの前に、ブラウザーなどの重いプログラムをとじてください。それと、ゲームに使わせるメモリが多すぎます。パソコンの { $pc } GBのうち { $now } GBです。{ $give } GBにするのがおすすめです。

crash-memory-give = [ゲームのメモリ](term-game-memory)が足りませんでした。使えるのは最大 { $now } GBでした。{ $give } GBにするのがおすすめです。パソコンには { $pc } GBあるので、ほかのプログラムの分もだいじょうぶです。

crash-memory-max = [ゲームのメモリ](term-game-memory)が足りませんでしたが、{ $now } GBより多くはあげられません。パソコンには全部で { $pc } GBしかないからです。ゲームの設定で描画距離を短くするか、Modを減らすと、よくなることがあります。

crash-memory-launcher = [ゲームのメモリ](term-game-memory)が足りませんでした。もっとあげてください。Minecraftランチャーで「インストール」を開いて、自分のバージョンを選び、「その他のオプション」をおして、「[JVM引数](term-jvm-args)」の -Xmx のあとの数字を大きくします（-Xmx6G は6 GBです）。

crash-memory-launcher-had = [ゲームのメモリ](term-game-memory)が足りませんでした（最大 { $mb } MBでした）。もっとあげてください。Minecraftランチャーで「インストール」を開いて、自分のバージョンを選び、「その他のオプション」をおして、「[JVM引数](term-jvm-args)」の -Xmx のあとの数字を大きくします（-Xmx6G は6 GBです）。

crash-memory-other = [ゲームのメモリ](term-game-memory)が足りませんでした。もっとあげてください。{ $launcher }で、このインスタンスの設定を開いて、メモリを増やします。

crash-memory-other-had = [ゲームのメモリ](term-game-memory)が足りませんでした（最大 { $mb } MBでした）。もっとあげてください。{ $launcher }で、このインスタンスの設定を開いて、メモリを増やします。

crash-java-mod = 「{ $name }」は、もっと新しいバージョンのMinecraft用です。[Java](term-java) { $need } が必要ですが、ゲームはJava { $have } で動いています。自分のゲーム用のバージョンを入れてください。

crash-java-some = あるModが、もっと新しいバージョンのMinecraft用です。[Java](term-java) { $need } が必要ですが、ゲームはJava { $have } で動いています。自分のゲーム用のModを入れてください。

crash-java-newer = あるModが、あなたのものより新しいバージョンのMinecraft用です。自分のゲーム用のModを入れてください。

crash-missing-in-game = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、ゲームの中にないものをさがしています。別のバージョンのMinecraft用に作られているからです。自分のゲーム用のバージョンを入れてください。

crash-missing-in-mod = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、「{ $owner }」の中にないものをさがしています。バージョンが合っていません。両方をアップデートしてください。最近「{ $owner }」をアップデートしたなら、前のバージョンにもどしてもいいです。

crash-missing-mod = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、ほかのModの一部（{ $part }）をさがしていますが、ありません。たぶん、もう1つModが必要です。Modのページに、何が必要か書いてあります。

crash-mixin = 「{ $name }」が、自分のコードをゲームに入れられませんでした。別のバージョンのMinecraft用だったり、ほかのModのじゃまをしていたりすると起きます。アップデートするか、オフにしてください。

crash-disk-full = ディスクがいっぱいで、ゲームがファイルを書けませんでした。場所をあけてください。「{ space-title }」で、何がいちばん場所を取っているか見られます。

crash-gpu = ゲームが弱いグラフィックスカード「{ $used }」で動いていました。パソコンにはもっと強い「{ $better }」があります。{ $os ->
    [windows] Minecraftでそれを使うようにしましょう。Windowsのグラフィックスの設定で「{ $browse }」をおして、{ $java ->
            [found] ゲームのJavaを選んで（パスはボタンでコピーできます）
           *[unknown] ゲームを起動している javaw.exe を選んで
        }、「{ $high }」にしてください。
    [macos] 強いほうを使うには、macOSのバッテリーの設定で、グラフィックスの自動切り替えをオフにしてください。
   *[other] 強いほうでゲームを起動してください。多くのランチャーにはそのための設定があります。なければ環境変数 DRI_PRIME=1 が役に立ちます（NVIDIAのカードなら prime-run コマンド）。
}
crash-browse = 参照
crash-high-performance = 高パフォーマンス

crash-driver = 問題がおきたのはゲームではなく、グラフィックスカードのドライバーです。たいてい、グラフィックスカードを作った会社のサイトから新しいドライバーを入れると直ります。

crash-driver-vendor = 問題がおきたのはゲームではなく、グラフィックスカードのドライバーです。たいてい、{ $vendor } のサイトから新しいドライバーを入れると直ります。

crash-maximum = { $rule } 以前
crash-fabric-missing = 当時は { $owner } に必要な { $target } がありませんでした。
crash-fabric-conflict = { $owner } は { $target } と互換性がありません。当時のバージョンは { $found } でした。
crash-fabric-version = { $owner } には { $target } が必要でした。当時のバージョンは { $found } でした。
crash-fabric-unknown = { $name } — 有効なバージョンを確認できません
crash-fabric-now = 現在のゲーム · { $list }
crash-startup = Modローダーがゲームを始めるのをやめました。足りないModがあるか、Modどうしが合っていません。「自分のゲーム」のページを見てください。直すボタンがもう出ているかもしれません。

crash-shaders-not-it = シェーダーは関係ありません。シェーダーがあってもなくても、ゲームはクラッシュしました。

crash-shaders-on = クラッシュしたとき、シェーダー { $names } がオンでした。

crash-shaders-try = クラッシュしたとき、シェーダー { $names } がオンでした。ほかのシェーダーを使うか、シェーダーなしであそんでみてください。クラッシュがなくなったら、シェーダーのせいです。

crash-suspect-gone = 「{ $name }」は、それからもうはずされています。クラッシュがもうおきないなら、原因はそれでした。

crash-suspect-updated = 「{ $name }」は、それからアップデートされました（前は { $then }、今は { $now }）。エラーがもう直っているかもしれません。

crash-suspect-off = 「{ $name }」を無効にして、ゲーム内で同じ操作をしてください。次にModを有効に戻し、結果を比べてください。

crash-no-suspect = レポートを見ても、どのModが悪いのかわかりません。クラッシュがまたおきるなら、レポートを開いて、Modを集めた人かModを作った人に見せてください。

crash-only-engine = エラーに出てくるのは、ほとんど何でも通るModだけです。それらが悪いことはめったにありません。クラッシュがまたおきるなら、その中のどれかを作った人にレポートを見せてください。

crash-pack = リソースパック「{ $name }」を少しのあいだオフにしてみるのもいいです。ゲームがこわれたところを、そのパックが変えています。
