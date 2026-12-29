crash-what-block = ブロック

crash-what-mob = Mob

crash-what-item = アイテム

crash-what-picture = 画像

crash-when = { $month }月{ $day }日{ $time }

crash-span-day = { $from }–{ $to }

crash-span-days = { $from } — { $to }

crash-pc-memory = パソコンの[メモリ](term-ram)が足りなくなって、[Java](term-java)が止まりました。ゲームの前に、ブラウザーなどの重いプログラムを閉じてください。

crash-pc-memory-too-much = パソコンの[メモリ](term-ram)が足りなくなって、[Java](term-java)が止まりました。ゲームの前に、ブラウザーなどの重いプログラムを閉じてください。それと、ゲームに使わせるメモリが多すぎます。パソコンの{ $pc } GBのうち{ $now } GBです。{ $give } GBにするのがおすすめです。

crash-memory-give = [ゲームのメモリ](term-game-memory)が足りませんでした。使えるのは最大{ $now } GBでした。{ $give } GBにするのがおすすめです。パソコンには{ $pc } GBあるので、ほかのプログラムの分も大丈夫です。

crash-memory-max = [ゲームのメモリ](term-game-memory)が足りませんでしたが、{ $now } GBより多くはあげられません。パソコンには全部で{ $pc } GBしかないからです。ゲームの設定で描画距離を短くするか、Modを減らすと、よくなることがあります。

crash-memory-launcher = [ゲームのメモリ](term-game-memory)が足りませんでした。もっとあげてください。Minecraftランチャーで「インストール」を開いて、自分のバージョンを選び、「その他のオプション」を押して、「[JVM引数](term-jvm-args)」の -Xmxのあとの数字を大きくします（-Xmx6Gは6 GBです）。

crash-memory-launcher-had = [ゲームのメモリ](term-game-memory)が足りませんでした（最大{ $mb } MBでした）。もっとあげてください。Minecraftランチャーで「インストール」を開いて、自分のバージョンを選び、「その他のオプション」を押して、「[JVM引数](term-jvm-args)」の -Xmxのあとの数字を大きくします（-Xmx6Gは6 GBです）。

crash-memory-other = [ゲームのメモリ](term-game-memory)が足りませんでした。もっとあげてください。{ $launcher }で、このインスタンスの設定を開いて、メモリを増やします。

crash-memory-other-had = [ゲームのメモリ](term-game-memory)が足りませんでした（最大{ $mb } MBでした）。もっとあげてください。{ $launcher }で、このインスタンスの設定を開いて、メモリを増やします。

crash-java-mod = 「{ $name }」は、もっと新しいバージョンのMinecraft用です。[Java](term-java) { $need }が必要ですが、ゲームはJava { $have }で動いています。自分のゲーム用のバージョンを入れてください。

crash-java-some = あるModが、もっと新しいバージョンのMinecraft用です。[Java](term-java) { $need }が必要ですが、ゲームはJava { $have }で動いています。自分のゲーム用のModを入れてください。

crash-java-newer = あるModが、あなたのものより新しいバージョンのMinecraft用です。自分のゲーム用のModを入れてください。

crash-missing-in-game = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、ゲームの中にないものを探しています。別のバージョンのMinecraft用に作られているからです。自分のゲーム用のバージョンを入れてください。

crash-missing-in-mod = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、「{ $owner }」の中にないものを探しています。バージョンが合っていません。両方をアップデートしてください。最近「{ $owner }」をアップデートしたなら、前のバージョンに戻してもいいです。

crash-missing-mod = { $who ->
        [named] 「{ $name }」
       *[some] あるMod
    }が、ほかのModの一部（{ $part }）を探していますが、ありません。たぶん、もう1つModが必要です。Modのページに、何が必要か書いてあります。

crash-mixin = 「{ $name }」が、自分のコードをゲームに入れられませんでした。別のバージョンのMinecraft用だったり、ほかのModのじゃまをしていたりすると起きます。アップデートするか、オフにしてください。

crash-loading = Mod「{ $name }」が読み込まれず、ゲームが止まりました。別のバージョンのMinecraft用だったり、Modにエラーがあったりすると起きます。アップデートするか、オフにしてください。

crash-disk-full = ディスクがいっぱいで、ゲームがファイルを書けませんでした。場所を空けてください。「{ space-title }」で、何がいちばん場所を取っているか見られます。

crash-gpu = ゲームが弱いグラフィックスカード「{ $used }」で動いていました。パソコンにはもっと強い「{ $better }」があります。{ $os ->
    [windows] Minecraftでそれを使うようにしましょう。Windowsのグラフィックスの設定で「{ $browse }」を押して、{ $java ->
            [found] ゲームのJavaを選んで（パスはボタンでコピーできます）
           *[unknown] ゲームを起動しているjavaw.exeを選んで
        }、「{ $high }」にしてください。
    [macos] 強いほうを使うには、macOSのバッテリーの設定で、グラフィックスの自動切り替えをオフにしてください。
   *[other] 強いほうでゲームを起動してください。多くのランチャーにはそのための設定があります。なければ環境変数DRI_PRIME=1が役に立ちます（NVIDIAのカードならprime-runコマンド）。
}
crash-browse = 参照
crash-high-performance = 高パフォーマンス

crash-driver = 問題が起きたのはゲームではなく、グラフィックスカードのドライバーです。たいてい、グラフィックスカードを作った会社のサイトから新しいドライバーを入れると直ります。

crash-driver-vendor = 問題が起きたのはゲームではなく、グラフィックスカードのドライバーです。たいてい、{ $vendor }のサイトから新しいドライバーを入れると直ります。

crash-maximum = { $rule }以前
crash-fabric-missing = 当時は{ $owner }に必要な{ $target }がありませんでした。
crash-fabric-conflict = { $owner }は{ $target }と互換性がありません。当時のバージョンは{ $found }でした。
crash-fabric-version = { $owner }には{ $target }が必要でした。当時のバージョンは{ $found }でした。
crash-fabric-unknown = { $name } — 有効なバージョンを確認できません
crash-fabric-now = 現在のゲーム · { $list }
crash-startup = Modローダーがゲームを始めるのをやめました。足りないModがあるか、Modどうしが合っていません。「自分のゲーム」のページを見てください。直すボタンがもう出ているかもしれません。

crash-shaders-not-it = シェーダーは関係ありません。シェーダーがあってもなくても、ゲームはクラッシュしました。

crash-shaders-on = クラッシュしたとき、シェーダー{ $names }がオンでした。

crash-shaders-try = クラッシュしたとき、シェーダー{ $names }がオンでした。ほかのシェーダーを使うか、シェーダーなしで遊んでみてください。クラッシュがなくなったら、シェーダーのせいです。

crash-suspect-gone = 「{ $name }」は、それからもう外されています。クラッシュがもう起きないなら、原因はそれでした。

crash-suspect-updated = 「{ $name }」は、それからアップデートされました（前は{ $then }、今は{ $now }）。エラーがもう直っているかもしれません。

crash-suspect-off = 「{ $name }」をオフにして、ゲーム内で同じ操作をしてください。次にModをもう一度オンにし、結果を比べてください。

crash-suspect-several = レポートを見ても、これらのModのうちどれが悪いのかわかりません。「{ $name }」から始めて、1つずつ確かめてください。オフにして、ゲーム内で同じ操作をし、またオンに戻します。どれかのModがないときにクラッシュしなければ、原因はたぶんそのModです。

crash-no-suspect = レポートを見ても、どのModが悪いのかわかりません。クラッシュがまた起きるなら、レポートを開いて、Modを集めた人かModを作った人に見せてください。

crash-only-engine = エラーに出てくるのは、ほとんど何でも通るModだけです。それらが悪いことはめったにありません。クラッシュがまた起きるなら、その中のどれかを作った人にレポートを見せてください。

crash-pack = リソースパック「{ $name }」を少しのあいだオフにしてみるのもいいです。ゲームが壊れたところを、そのパックが変えています。
