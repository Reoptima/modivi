# Texts of src/search.rs.

## The search window (Ctrl+K)

search-button = 検索
    .tip = なんでも探せます：ページ、Mod、Modの設定（{ $keys }）
search-hint = なにを探しますか？ ページ、Mod、設定
search-start = たとえば：「重い」「Sodium」「霧」「元に戻す」。
search-nothing = 見つかりませんでした。ほかの言葉を試すか、Modrinthで探してください。
search-reading = Modの設定を読んでいます…
search-layout = 違うキーボード配列になっていたようです。「{ $query }」を探します。
search-group-places = ページと操作
search-group-items = 入っているもの
search-more = あと{ $n }件：表示する
search-modrinth = Modrinthで「{ $query }」を探す
    .sub = あなたのゲームに合う新しいMod
search-keys-pick = 選ぶ
search-keys-open = 開く
search-keys-close = 閉じる
search-key-enter = Enter
search-key-esc = Esc
search-kind = { $kind ->
    [pack] リソースパック
    [shader] シェーダー
    [datapack] データパック
    [plugin] プラグイン
    [library] ライブラリ
   *[mod] Mod
}
search-off = オフ
search-on-value = オン
search-off-value = オフ

## Where each place is in the window: under its name

search-spot-menu = メニュー
search-spot-settings = { main-nav-more } · { setup-title }
search-spot-share = { main-nav-more } · { sharing-title }

## The pages and actions, and other words someone may look for them by

search-go-home = 自分のゲーム：遊べるか
    .words = ホーム はじめ チェック 問題 エラー すべて直す 準備 ワールド 遊べる
search-go-mods = 自分のMod
    .words = Modパック 一覧 入っている オン オフ はずす 外す 削除 ライブラリ
search-go-updates = アップデート
    .words = すべてアップデート ぜんぶ更新 新しいバージョン 古い 更新 { pages-tab-mods } { pages-tab-packs } { pages-tab-shaders }
search-go-off = オフのMod
    .words = 無効 止めた 動かない
search-go-packs = { pages-tab-packs }
    .words = テクスチャ 画像 音
search-go-shaders = { pages-tab-shaders }
    .words = 影 光 グラフィック きれい Iris Oculus
search-go-datapacks = { pages-tab-datapacks }
    .words = ワールド
search-go-catalog = { main-nav-catalog }
    .words = 新しいMod カタログ ダウンロード 入れる 追加 Modrinth リソースパック シェーダー
search-go-crashes = { main-nav-crashes }
    .words = 落ちる 強制終了 起動しない 始まらない エラー 壊れた こわれた
search-go-more = { main-nav-more }
    .words = ほか メニュー
search-go-upgrade = { pages-tab-upgrade }
    .words = ゲームを更新 バージョン変更 Minecraft マイクラ
search-go-speed = { speed-title }
    .words = ラグ 重い カクカク 遅い fps 軽くする 高速化 最適化 描画距離 Sodium Lithium メモリ RAM
search-go-keys = { keys-title }
    .words = 操作設定 キー設定 ボタン かぶり 同じキー 二つの操作 割り当て
search-go-server = { more-server }
    .words = サーバー マルチプレイ 入れる 接続 サーバーのMod
search-go-own-server = { own_server-title }
    .words = 自分のサーバー 自分用 サーバーのフォルダー server.properties eula サーバーのMod 同期 同じにする Fabric Forge NeoForge Paper
search-go-share = { sharing-title }
    .words = わたす 送る 保存 ファイル mrpack 画像 Wi-Fi 書き出し Mod一覧
search-go-take = ほかの人のModパックをもらう
    .words = 受け取る 読み込む 開く ファイル mrpack 画像 Wi-Fi 友だち
search-go-world = { world_share-title }
    .words = ワールド共有 ワールドを送る ワールド保存 マップ 友だち
search-go-history = { history-title }
    .words = 変更の記録 履歴 元に戻す 取り消し 戻す もどす バックアップ 何が変わった 履歴
search-go-cleaning = { space-title }
    .words = ディスクの空き 空ける 掃除 古いものを消す バックアップ ログ レポート キャッシュ
search-go-access = { access-title }
    .words = アクセシビリティ 大きな文字 文字サイズ 小さい 見にくい コントラスト ハイコントラスト ナレーター スクリーンリーダー NVDA アニメーション 動き 通知 メッセージ
search-go-settings = Modiviの設定
    .words = オプション プログラム ベータ バージョン
search-go-memory = { setup-memory-title }
    .words = RAM ギガバイト メモリ不足 割り当て
search-go-language = ウィンドウの言葉
    .words = 言語 翻訳 日本語 英語 language
search-go-update = Modiviのバージョンとアップデート
    .words = Modiviを更新 アップデート確認 バージョン 番号 ベータ版 新しい
search-go-playful = { setup-playful }
    .words = アニメーション 動き 楽しい いきいき はずむ 火花 チェック アニメーションをオフ
search-go-festive = { setup-festive }
    .words = 冬 雪 正月 新年 クリスマス 飾り 雪を消す オフ
search-go-card = { setup-card-title }
    .words = グラフィックカード グラボ gpu nvidia geforce rtx intel amd radeon 3d なめらか バッテリー
search-go-parts = { setup-parts }
    .words = ダウンロード 遅い 止まる 固まる 途切れる 進まない 小分け
search-go-folder = { more-folder }
    .words = フォルダーを開く .minecraft エクスプローラー ファイル
search-go-tune = { settings-all-title }
    .words = config コンフィグ Modのオプション シェーダーの設定
search-go-tour = { setup-tour-title }
    .words = ヘルプ 使い方 ヒント チュートリアル どこ
search-go-play = プレイ
    .words = ゲームを始める 起動 ランチャー 遊ぶ
search-go-check = もう一度チェック
    .words = 再チェック 再確認 確認 更新 Modをチェック
search-go-quiz = { quiz-title }
    .words = アンケート 選ぶ えらぶ 何を入れる Modで遊び始める スターターセット Fabric NeoForge ローダー 友だち用Mod シェーダー 地図
search-go-tips = { tour-tips }
    .words = ヒント ガイド 案内 チュートリアル グループ そのほか ワールド 地図
search-go-news = { tour-news }
    .words = 新機能 記事 できること 画像 バージョン このプログラムについて
search-go-support = { support-title }
    .words = 支援 応援 手伝う スター 星 github ギットハブ リンク 教える 寄付 ドネーション ko-fi kofi patreon パトレオン アイデア 提案 感想
search-go-game = ゲームをえらぶ
    .words = ゲームのバージョン 起動構成 ランチャー Prism Modrinth App CurseForge ATLauncher

search-go-ai = { mcp-title }
    .words = AI 人工知能 claude chatgpt codex mcp 接続
search-go-wait = { setup-wait-title }
    .words = 待つ 待ち 秒 タイマー カウントダウン 消す すぐ ボタン 待たない

search-at-tip = @ とModの名前で、そのModの中だけを探せます。
search-no-mod = 「{ $name }」というModは入っていません。
search-mod-nothing = このModでは何も見つかりませんでした。ほかの言葉で試してください。
