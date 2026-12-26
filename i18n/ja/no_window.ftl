no_window-title = Modiviを開けませんでした
no_window-text =
    Modiviのウィンドウを開けませんでした。多くの場合、原因はグラフィックカードです。ウィンドウの描画に使うOpenGLは、そのドライバーに含まれています。

    1. グラフィックドライバーを更新してください（Intel、AMD、NVIDIA）。
    2. このコンピューターにリモートで接続している場合や、Modiviを仮想マシンで開いている場合は、コンピューター本体で直接開いてください。

    エラーの内容: { $error }

no_window-why = Modiviのウィンドウの描画にはOpenGLを使い、それが動かないときはDirect3Dを使います。どちらもグラフィックドライバーに含まれていますが、このコンピューターではどちらも起動しませんでした。
no_window-do-update = グラフィックドライバーを更新して、コンピューターを再起動してください。新しいドライバーは{ $maker }のサイトにあります。ノートパソコンなら、そのメーカーのサイトにもあります。
no_window-do-update-any = グラフィックドライバーを更新して、コンピューターを再起動してください。新しいドライバーは、グラフィックカードかコンピューターのメーカーのサイトにあります。
no_window-do-install = { $maker }のグラフィックカード用のドライバーが入っていません。Windowsは予備のドライバーで描画していて、そのOpenGLは古すぎます。{ $maker }のサイトからドライバーを入れて、コンピューターを再起動してください。
no_window-do-broken = Windowsによると、グラフィックカードが動いていません（コード { $code }）。理由は「デバイス マネージャー」のグラフィックカードのプロパティに書かれています。たいていは、ドライバーを入れ直してコンピューターを再起動すると直ります。
no_window-do-remote = このコンピューターにリモートで接続しています。その場合、OpenGLはよく動かないことがあります。コンピューター本体でModiviを開いてください。
no_window-do-machine = Modiviは仮想マシン（{ $machine }）で開かれていて、そのグラフィックカードでは必要なOpenGLが使えません。仮想マシンの設定で3Dアクセラレーションをオンにするか、普通のコンピューターでModiviを開いてください。
no_window-do-again = 今はOpenGLが応答しています。Modiviをもう一度開いてください。それでもウィンドウが出ないときは、グラフィックドライバーを更新してください。
no_window-card = グラフィックカード: { $name }、ドライバー { $version }（{ $year }/{ $month }/{ $day }）
no_window-card-bare = グラフィックカード: { $name }
no_window-error = Windowsのエラー: { $said }（{ $call }、{ $code }）
no_window-error-none = Windowsは理由を示しませんでした（{ $call }）
no_window-error-old = ここのOpenGL: { $version }。Modiviには2.0以降が必要です。
no_window-error-other = エラーの内容: { $error }
no_window-site = { $maker }のサイトを開く
no_window-copy = コピー
no_window-copied = コピーしました。
