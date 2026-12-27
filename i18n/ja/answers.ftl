answers-fix = トラブルの解決
answers-install = Modの導入と設定
answers-files = ワールド、ファイル、描画
answers-more = マルチプレイと操作
answers-empty = 見つかりません。「クラッシュ」「戻す」「キー」など、単語を一つだけ入力してみてください。
answers-blocked = 別の画面を開くには、ヘルプを閉じて編集中の作業を終えてください。
answers-walk = Modiviの概要
answers-noqueue = 待機中の処理はありません。次のインストール時に進み具合が表示されます。
answers-results = 関連する質問
answers-tip = 注意点
answers-glossary = 用語集の検索結果
answers-back = 一覧に戻る
answers-stop = どう なぜ ゲーム の が を は

answers-crash = ゲームが起動しないのはなぜ？
    .words = { main-nav-crashes } 起動できない 開かない 落ちる クラッシュ 起動エラー minecraft
    .answer = まず「{ main-nav-home }」でエラーを確認します。ゲームが閉じた場合は直近のクラッシュを調べます。
    .steps = 「{ main-refresh }」を押し、ゲームのバージョンとローダーがModの条件に合うか確認します。
        「{ main-nav-crashes }」で発生時刻と直前の変更を照合します。アップデート後なら「{ history-title }」も確認します。
    .note = Modiviはパソコンの中のログとレポートを解析します。記録がない場合は選んでいる起動構成を確認してください。ホームの通知を非表示にしてもレポートは残ります。
    .open = { tour-open } · { main-nav-crashes }

answers-undo = Modを以前のバージョンに戻すには？
    .words = { history-title } ダウングレード 戻したい 更新 取り消し 復元 バックアップ 履歴
    .answer = バックアップがあれば、その変更に含まれるファイルをまとめて戻せます。
    .steps = ゲームを閉じ、「{ history-title }」でアップデートの記録を開いてバージョンとファイルを確認します。
        「{ history-undo }」の矢印を押して確定します。復元も履歴に残ります。
    .note = 重複を防ぐため、同じファイルの変更は新しい順に戻します。コピーがなければModのページで「{ pages-other-versions }」を確認します。
    .open = { tour-open } · { history-title }

answers-library = なぜ別のModも必要？
    .words = { main-nav-build } 依存関係 前提Mod ライブラリ 足りない 必須 fabric api
    .answer = 複数のModが共通の処理に使うライブラリは、見た目に変化がない場合があります。
    .steps = 「{ main-nav-build }」でModを開き、「{ page-fact-requires }」と追加のダウンロードを照合します。
        「{ pages-tab-libraries }」でライブラリを開き、「{ page-fact-needed-by }」で依存するModを確認します。
    .note = 不足している場合は「{ main-nav-home }」でバージョンとローダーに合う解決策を探します。
    .open = { tour-open } · { main-nav-build }

answers-queue = 止まったダウンロードを再開するには？
    .words = { queue-title } キュー 一時停止 中断 再試行 通信
    .answer = 進捗欄に、接続待ちかゲームの終了待ちかが表示されます。
    .steps = 「{ queue-more }」を押し、表示に従ってゲームを閉じるか再接続します。
        一時停止中なら「{ queue-go-on }」を押します。失敗した場合は再試行が表示されていれば選びます。
    .note = 再試行するのは失敗した操作だけです。導入済みのファイルは残ります。
    .open = { tour-open } · { queue-title }

answers-speed = FPSを上げるには？
    .words = { speed-title } 重い 遅い カクつく ラグ 高速化 メモリ RAM
    .answer = 描画距離を短くすると負荷が下がります。
    .steps = 「{ main-nav-more }」の「{ speed-title }」を開き、「{ speed-distance }」の推奨値を確認します。
        推奨値を適用するか、対応Modの「{ speed-install }」を押します。再起動後にFPSを比べます。
    .note = 設定がなければ一度ゲームを起動して終了します。「{ history-title }」で変更を戻せます。
    .open = { tour-open } · { speed-title }

answers-issues = 同じクラッシュの報告はある？
    .words = { main-nav-crashes } github 作者 既知の不具合 類似 エラー
    .answer = 対象のクラッシュについてGitHubを検索します。ローダーが起動を拒否した場合はパソコンの中のログだけを解析します。
    .steps = 「{ main-nav-crashes }」を開くと現在の問題は自動検索されます。過去のものは「{ pages-authors-search }」があれば押します。
        結果を開いてエラーとバージョンを比べます。似ていても原因が同じとは限りません。
    .note = GitHubに送るのはエラーの単語とメソッド名だけです。結果がなければ最近の変更を確認します。
    .open = { tour-open } · { main-nav-crashes }

answers-game = Minecraftの起動構成を切り替えるには？
    .words = { games-title } プロフィール フォルダー ランチャー prism modrinth 消えた
    .answer = 選んだ起動構成によってMod、ワールド、バックアップが変わります。
    .steps = 起動構成が複数ある場合は「{ main-play }」の上の名前を押し、ランチャーとバージョンを確認します。
        対象の「{ games-show }」を押し、「{ main-nav-build }」を確認します。
    .note = 見つからなければランチャーで作成し、「{ games-again }」を押します。
    .open = { tour-open } · { games-title }

answers-quiz = 最初はどのModを選べばいい？
    .words = { quiz-title } 初心者 おすすめ ローダー fabric forge
    .answer = ゲームのバージョンと目的に合う候補が表示されます。
    .steps = 「{ quiz-title }」を開き、必要ならローダーを選んで「{ quiz-next }」を押します。
        「{ quiz-faster }」などの目的を選び、一覧を確認して「{ quiz-ok }」で導入を確定します。
    .note = 候補がなければModrinthへの接続を確認するか、「{ main-nav-catalog }」を開きます。
    .open = { tour-open } · { quiz-title }

answers-catalog = 名前でModを探して入れるには？
    .words = { main-nav-catalog } カタログ ダウンロード インストール 検索 modrinth
    .answer = カタログにはゲームに対応する配布版が表示されます。
    .steps = 「{ main-nav-catalog }」で名前を入力し、Enterを押して説明を読みます。
        「{ catalog-install }」を押し、追加ファイルを確認して確定します。「{ main-nav-build }」に反映されます。
    .note = 結果がなければ「{ catalog-reset }」を試し、「{ catalog-hide }」を確認します。ローダーに未対応の場合もあります。
    .open = { tour-open } · { main-nav-catalog }

answers-mods = Modを削除せず無効にするには？
    .words = { main-nav-build } オフ 有効化 外す 導入済み jar 更新
    .answer = ファイルを残したまま次回の読み込みを止められます。
    .steps = 「{ main-nav-build }」でスイッチを切り、ワールドに関する警告を読みます。
        「{ pages-show-off }」で再び有効にできます。Modのページには「{ pages-other-versions }」もあります。
        アップデートする場合は「{ pages-show-updates }」を選び、導入前に変更内容を確認します。
    .note = そのModを必要とするワールドは開かないでください。ブロックやアイテムが永久に失われる恐れがあります。
    .open = { tour-open } · { main-nav-build }

answers-upgrade = MinecraftをアップデートしたあともModは使える？
    .words = { pages-tab-upgrade } 互換性 バージョン変更 移行
    .answer = インストールせずに対応状況を調べられます。
    .steps = 「{ main-nav-more }」の「{ pages-tab-upgrade }」でバージョンを選び、「{ upgrade-check }」を押します。
        無効になるModを確認します。ワールドが必要とする場合はアップデートを延期します。
    .note = ほかのランチャーのゲームでは、そのランチャーでバージョンを変更します。
    .open = { tour-open } · { pages-tab-upgrade }

answers-tune = Modの設定を探すには？
    .words = { settings-all-title } config オプション 項目 検索 変更 保存
    .answer = 名前、キー、説明の一部で検索できます。
    .steps = 「{ settings-all-title }」の「{ settings-search }」に入力して結果を選びます。
        値を変えて「{ settings-save }」を押し、確定前に変更点を確認します。
    .note = 元のキー名も試してください。ファイルがなければModを入れて一度起動します。
    .open = { tour-open } · { settings-all-title }

answers-map = ワールドのマップを見るには？
    .words = { main-nav-home } セーブ マップ 地形 ディメンション 3d
    .answer = このパソコンに保存された地形を使ってマップを描きます。
    .steps = 「{ main-nav-home }」の「{ pages-home-worlds }」でワールドを選びます。
        「{ world-tab-map }」でディメンションを選んで拡大します。「{ world_map-3d }」で立体表示できます。
    .note = 未探索の場所は空白になることがあります。ワールドがなければ起動構成とフォルダーを確認します。
    .open = { tour-open } · { main-nav-home }

answers-trim = ワールドの容量を減らすには？
    .words = { main-nav-home } 切り取り 地形 チャンク 削除 縮小
    .answer = 削除した場所の建物も消えます。再訪時に地形が生成されます。
    .steps = ゲームを閉じ、「{ main-nav-home }」でワールドを開きます。「{ world-tab-trim }」で各ディメンションを確認します。
        「{ world_trim-tool-keep }」で建物を保護します。「{ world_trim-go }」を押し、確定前に範囲を確認します。
    .note = 「{ history-title }」のバックアップで復元できますが、容量を使います。バックアップの削除は取り消せません。
    .open = { tour-open } · { main-nav-home }

answers-disk = ディスクの空きを増やすには？
    .words = { space-title } 掃除 キャッシュ バックアップ 削除 容量不足
    .answer = 使用量を確認し、不要な古いログから整理します。
    .steps = 「{ space-title }」で集計を待ち、「{ space-free-title }」を探します。
        対象を確認してから「{ common-delete-forever }」を選びます。「{ space-again }」で結果を確認します。
    .note = 使用中ならゲームを閉じます。削除したバックアップは復元できません。
    .open = { tour-open } · { space-title }

answers-packs = ZIPのリソースパックを入れるには？
    .words = { pages-tab-packs } テクスチャ 音 圧縮
    .answer = 元のファイルを残し、コピーしたパックを有効にします。
    .steps = ゲームを閉じ、「{ main-nav-build }」の「{ pages-tab-packs }」で「{ pages-build-file-pack }」を押します。
        ZIPを選んで確定します。起動後にテクスチャや音を確認します。
    .note = 認識されなければZIP直下のpack.mcmetaを確認します。「{ history-title }」で取り消せます。
    .open = { tour-open } · { pages-tab-packs }

answers-shaders = シェーダーを有効にするには？
    .words = { pages-tab-shaders } 影 光 iris 描画 zip
    .answer = Irisなどの対応Modが必要です。同時に使えるのは一つです。
    .steps = ゲームを閉じ、「{ main-nav-build }」の「{ pages-tab-shaders }」で「{ pages-build-file-shader }」を押します。
        ZIPを選んで確定し、スイッチを確認して起動します。
    .note = 変化がなければIrisとローダーを確認します。無効にしてFPSを比較できます。
    .open = { tour-open } · { pages-tab-shaders }

answers-data = データパックはどこで有効にする？
    .words = { pages-tab-datapacks } datapack zip レシピ ワールド
    .answer = ワールドごとにMinecraft内で有効にします。
    .steps = 「{ main-nav-build }」の「{ pages-tab-datapacks }」でファイルの対象ワールドを確認します。
        作成時にパックを選びます。既存のワールドではコマンドが許可されていれば /datapack list を使います。
    .note = ZIPをドラッグしても導入できません。ワールドのdatapacksフォルダーを確認します。
    .open = { tour-open } · { pages-tab-datapacks }

answers-share = 友だちにModパックを送るには？
    .words = { sharing-title } 共有 受信 wifi コード ファイル 画像 mrpack
    .answer = 同じWi-Fiを使うか、チャットでファイルや画像を送ります。
    .steps = 「{ sharing-title }」の「{ sharing-give }」で内容を確認し、「{ sharing-wifi-start }」を押します。コードを表示したままにします。
        もう一台のパソコンで「{ sharing-take }」「{ sharing-take-wifi-find }」を選び、コードを照合して「{ sharing-take-get }」を押します。
    .note = 見つからなければネットワークを確認するか、.mrpackを送って「{ sharing-take-file-choose }」で開きます。
    .open = { tour-open } · { sharing-title }

answers-server = サーバーに入れないのはなぜ？
    .words = { server-title } 接続 アドレス ポート 拒否 友達
    .answer = サーバーが公開する情報とバージョンやModを比較します。
    .steps = 「{ server-title }」でサーバーを選ぶか、アドレスを入力して「{ server-address.check }」を押します。
        バージョンと不足Modを確認し、修正後に再確認します。
    .note = 応答がなければアドレスとポートを確認します。Mod一覧が非公開の場合、バージョンが同じでも入れないことがあります。
    .open = { tour-open } · { server-title }

answers-keys = 同じキーの二つの操作を分けるには？
    .words = { keys-title } 競合 キーボード 操作 変更 割り当て
    .answer = 同時に動く操作の片方に別のキーを割り当てます。
    .steps = ゲームを閉じ、「{ keys-title }」で競合を探して「{ keys-change-button }」を押します。
        空いているキーを押し、「{ keys-change-ok }」を選びます。次の起動から有効です。
    .note = 設定がなければ一度起動して終了します。「{ history-title }」で戻せます。
    .open = { tour-open } · { keys-title }

answers-setup = ベータ版のアップデートを非表示にするには？
    .words = { setup-title } modivi 言語 テーマ 外観 チャンネル アルファ 設定
    .answer = 今後の提案だけが変わり、導入済みのファイルは残ります。
    .steps = 歯車で「{ setup-title }」を開き、「{ pages-tab-mods }」を選びます。言語とテーマは「{ setupflow-look }」にあります。
        「{ setup-channel-title }」で「{ setup-channel-release }」を選び「{ setupflow-apply }」を押します。次回から安定版だけが表示されます。
    .note = アップデートが消えたらベータ版のみの可能性があります。安定版を待つか元に戻します。
    .open = { tour-open } · { setup-title }

answers-access = 文字を大きくして動きを減らすには？
    .words = { access-title } フォント 拡大 アニメーション コントラスト アクセシビリティ
    .answer = Modiviの表示はゲームとは別に設定できます。
    .steps = 「{ main-nav-more }」の「{ access-title }」で「{ access-text }」を大きくします。
        「{ access-calm }」を有効にします。読みにくければ「{ access-contrast }」も試します。
    .note = 動きが戻らなければシステムのアニメーション設定を確認します。
    .open = { tour-open } · { access-title }

answers-search = 目的の画面をすぐ開くには？
    .words = { search-button } 検索 ctrl k 虫眼鏡 ファイル ショートカット
    .answer = 全体検索では画面、Mod、設定を探せます。ヘルプの検索は独立しています。
    .steps = ヘルプを閉じ、「{ search-button }」または{ $keys }で単語を入力します。
        矢印キーで選んでEnterを押します。先頭に @sodium を付けると対象を絞れます。
    .note = 設定は日本語で二文字以上入力します。結果がなければ、選んでいる起動構成を確認します。
    .open = { tour-open } · { search-button }
