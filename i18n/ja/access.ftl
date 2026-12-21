# Texts of src/access: «Специальные возможности» — the section in «Ещё», and the welcome shown once when the
# system has some of it on. Features are named by what they do, never by groups of people.

# The section's name, as Minecraft and Windows have it: the page, its card in «Ещё», the welcome, the search.
access-title = アクセシビリティ
access-about = Modivi が文字、色、動きをどう見せるか。「{ common-as-system }」はパソコンの設定に合わせます。

## The choices of a part ({ common-as-system } comes first)
access-on = オン
access-off = オフ
# «Меньше движения»: always less motion, or never.
access-always = いつも
access-never = しない

## The parts of the section
access-contrast = ハイコントラストモード
    .text = くっきりした色で、文字や枠やアイコンが見やすくなります。
# Under a part's choices, when the system has it on now.
access-contrast-system = いまシステムでハイコントラストがオンです。
access-text = 文字の大きさ
    .text = ウィンドウの中のものがすべて大きくなります。文字も、ボタンも、アイコンも。
    .keys = キーでも変えられます：{ $key } とプラスかマイナス。{ $key } と 0 でシステムと同じ大きさに。
# $n: the system's text size in per cent.
access-text-system = システムの文字はふつうより大きめです：{ $n }%。
access-calm = 動きを減らす
    .text = ウィンドウやリストが、なめらかに動かずにすぐ出てきます。
access-calm-system = いまシステムでアニメーション効果がオフです。
access-calm-playful = 「{ setup-title }」の楽しいアニメーションもオフにします。
access-messages = メッセージ
    .text = ウィンドウの下に、したことを知らせるメッセージと「{ windows-undo }」ボタンが出ます。
access-stay = メッセージを自動で消さない
    .tip = 「{ windows-toast-hide }」を押すまでメッセージが残ります。
# A tick: the messages stay as long as the system's notifications, which stay longer. $n: seconds.
access-notices = システムの通知と同じ時間だけ出す：{ $n }秒
access-reader = スクリーンリーダー
access-reader-windows = Modivi はスクリーンリーダーで使えます：NVDA、JAWS、ナレーター。
access-reader-mac = Modivi はスクリーンリーダーの VoiceOver で使えます。
access-reader-linux = Modivi はスクリーンリーダーの Orca で使えます。
access-reader-on = いまスクリーンリーダーが動いています。

## The welcome, shown once when the system has something of it on
access-welcome-lead = システムでオンになっているもの：
# The tick under each thing the system has on.
access-welcome-use = Modivi でも使う
# For a screen reader: the same tick, with what it is about.
access-welcome-use-for = Modivi でも使う：{ $what }
# $n: the system's text size in per cent.
access-welcome-text = 大きな文字：{ $n }%
# $n: seconds.
access-welcome-notices = 通知を長めに表示：{ $n }秒
    .text = Modivi のメッセージも長めに出ます。
access-welcome-reader = スクリーンリーダーが動いています
access-welcome-later = あとからでも変えられます：「{ main-nav-more }」→「{ access-title }」
access-welcome-go = 続ける
