# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Nimbraについて
menu-app-check-for-updates = アップデートを確認…
menu-app-settings = 設定…
menu-app-hide-nimbra = Nimbraを隠す
menu-app-hide-others = ほかを隠す
menu-app-show-all = すべてを表示
menu-app-quit-nimbra = Nimbraを終了

menu-file = ファイル
menu-file-new-message = 新規メッセージ
menu-file-check-for-mail = 新着メールを確認
menu-file-print-conversation = 会話をプリント…
menu-file-print-this-message = このメッセージをプリント…
menu-file-close-window = ウインドウを閉じる

menu-edit = 編集
menu-edit-cut = カット
menu-edit-copy = コピー
menu-edit-paste = ペースト
menu-edit-select-all = すべてを選択
menu-edit-find-mail = メールを検索
menu-edit-command-palette = コマンドパレット…

menu-view = 表示
menu-view-show-or-hide-sidebar = サイドバーを表示/非表示
menu-view-show-or-hide-list = リストを表示/非表示
menu-view-original-formatting-or-reader = オリジナルのフォーマット/リーダー
menu-view-default-text-size = デフォルトの文字サイズ
menu-view-bigger-text = 文字を大きく
menu-view-smaller-text = 文字を小さく
menu-view-actual-size = 実際のサイズ
menu-view-zoom-in = 拡大
menu-view-zoom-out = 縮小

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = 外観
menu-appearance-system = システム
menu-appearance-light = ライト
menu-appearance-dark = ダーク
menu-appearance-switch-light-and-dark = ライト/ダークを切り替え

menu-message = メッセージ
menu-message-reply = 返信
menu-message-reply-all = 全員に返信
menu-message-forward = 転送
menu-message-forward-as-attachment = 添付ファイルとして転送
menu-message-mark-done = 完了にする
menu-message-mark-read-or-unread = 既読/未読にする
menu-message-star = スターを付ける
menu-message-snooze = スヌーズ…
menu-message-move-to = 移動…
menu-message-move-to-trash = ゴミ箱に入れる
menu-message-report-spam = 迷惑メールとして報告
menu-message-undo = 取り消す

# The system's Window menu: macOS adds its list of windows to it.
menu-window = ウインドウ
menu-window-minimize = しまう
menu-window-close-window = ウインドウを閉じる

menu-window-button-minimize = 最小化
menu-window-button-maximize = 最大化
menu-window-button-restore = 元に戻す

menu-help = ヘルプ
menu-help-report-a-problem = 問題を報告…
menu-help-keyboard-shortcuts = キーボードショートカット
menu-help-release-notes = リリースノート
menu-help-diagnostics = 診断…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = 新規メッセージ
menu-dock-inbox = 受信ボックス
menu-dock-starred = スター付き
menu-dock-snoozed = スヌーズ中
menu-dock-drafts = 下書き
menu-dock-sent = 送信済み

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = コマンド、メールボックス、検索語を入力
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] フォルダまたはラベル
        [1] フォルダまたはラベル
       *[other] { $n }件の会話の移動先フォルダまたはラベル
    }
palette-move-to = 移動…
palette-label = ラベル…
palette-hide-images = リーダー表示で画像を非表示にする
palette-show-images = リーダー表示で画像を表示
palette-snooze = スヌーズ…
palette-all-inboxes = すべての受信ボックス
# Beside an account's row, dimmed.
palette-account = アカウント
# The last row while typing; $words is what was typed.
palette-search-mail = メールで「{ $words }」を検索
palette-inbox = 受信ボックス
palette-spam = 迷惑メール
palette-new-folder = 新規フォルダ…
palette-new-label = 新規ラベル…
# Group headings, shown in capitals.
palette-head-conversation = この会話
palette-head-commands = コマンド
palette-head-go-to = 移動
palette-head-mail = メール
palette-head-recent = 最近
palette-head-move-to = 移動先
palette-head-everywhere = すべての場所
# The badge before the field in Move to.
palette-move-to-badge = 移動先
palette-nowhere = 移動先がまだありません。
palette-no-matches = 一致する項目はありません
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = 移動
palette-enter-open = 開く
palette-enter-search = 検索
palette-enter-run = 実行
palette-hint-navigate = 選択
palette-hint-commands = コマンド
palette-hint-close = 閉じる

menu-message-view-source = ソースを表示 (.eml)
palette-view-source = 生のメッセージを表示 (.eml)
palette-copy-source = 生のメッセージをコピー (.eml)
