# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = サイドバーを表示/非表示
sidebar-back = 戻る
sidebar-forward = 進む
sidebar-check-mail = 新着メールを確認

## Offline

sidebar-offline = オフライン
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = オフライン · { $n }件待機中
sidebar-offline-detail = 変更は保存され、接続が戻ると送信されます

## Search field

sidebar-search = メールを検索
sidebar-clear-search = 検索を消去

## Section titles, drawn in capitals

sidebar-section-split = 分割受信ボックス
sidebar-section-accounts = アカウント
sidebar-section-mailbox = メールボックス
sidebar-section-labels = ラベル
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = フォルダ

## Rows

sidebar-all-inboxes = すべての受信ボックス
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n }件を非表示
sidebar-hide-again = もう一度隠す
sidebar-new-label = 新規ラベル
sidebar-new-folder = 新規フォルダ
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = 中のラベルを表示
sidebar-show-folders-inside = 中のフォルダを表示
sidebar-hide-labels-inside = 中のラベルを隠す
sidebar-hide-folders-inside = 中のフォルダを隠す

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = チーム
sidebar-demo-calendar = カレンダー
sidebar-demo-newsletters = ニュースレター
sidebar-demo-other = その他
sidebar-demo-product = プロダクト
sidebar-demo-design = デザイン
sidebar-demo-finance = 経理
sidebar-demo-travel = 旅行
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = 仕事 · 3アカウント

## Updates, above Settings

# The update card's button.
sidebar-update-restart = 再起動
sidebar-update-install = アップデート
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version }の準備ができました
sidebar-update-available = Nimbra { $version }が利用可能です
sidebar-update-restart-detail = 再起動してアップデート
sidebar-update-install-detail = アップデートをインストール
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version }にアップデートしました
sidebar-read-changelog = 変更履歴を読む
sidebar-open-release-notes = リリースノートを開く
sidebar-dismiss = 閉じる

## The Settings row at the bottom

sidebar-settings = 設定
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] { $n }個のアカウント
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = メールをダウンロード中
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = サーバーなしでも開いたり検索したりできるよう、メールをこのコンピュータに保存しています
sidebar-downloaded = メールのダウンロード完了

sidebar-polling = 定期確認中
sidebar-push-connecting = 接続中
sidebar-push-retrying = 再接続中
sidebar-ws-listening = WebSocketで新着メールを待機中
sidebar-sse-listening = SSEで新着メールを待機中
sidebar-last-inbox-push = 新着メールを含む最終プッシュ通知：{ $time }
sidebar-sync-starting = 同期中
sidebar-sync-count = { $n ->
   *[other] { $count }件の会話を同期済み
}
