# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = 新規メッセージ
compose-reply = 返信
compose-pill-draft = 下書き

# Fields
compose-from = 差出人
compose-from-tip = 別のアドレスから送信
compose-to = 宛先
compose-cc = Cc
compose-bcc = Bcc
compose-subject = 件名
compose-body-placeholder = メッセージを入力…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = CcとBccを追加
compose-hide-cc-bcc = CcとBccを隠す
compose-moving-attachments = 添付ファイルを移動しています…

# The formatting toolbar (tooltips).
compose-format-bold = 太字
compose-format-italic = 斜体
compose-format-underline = 下線
compose-format-link = リンク
compose-format-bullets = 箇条書き
compose-format-numbers = 番号付きリスト
compose-format-quote = 引用
compose-format-clear = フォーマットを消去

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = ポップアウト
compose-dock = 会話の下に戻す
compose-open-window = 別ウインドウで開く
compose-close = 閉じる
compose-back-into-window = ウインドウに戻す

# Attachments
compose-attach = 添付
compose-attach-files = ファイルを添付
compose-preview-file = プレビュー
compose-remove-file = 削除
compose-files-fold = 1行で表示
compose-files-unfold = すべての添付ファイルを表示
compose-no-folders = フォルダは添付できません。先にZIPに圧縮してください。
compose-too-large = 添付ファイルは合計25 MBまでです。

# The bottom row: what is happening, and its buttons.
compose-status-sending = 送信中…
compose-status-saving = 保存中…
compose-status-saved = 下書きに保存しました
compose-status-sample = サンプルモード：何も送信されません。
compose-status-drop = ここにファイルをドロップして添付します。
compose-discard-draft = 下書きを破棄
compose-send-later = あとで送信
compose-send-later-tip = Nimbraの起動中に、この{ -device }から送信されます
compose-send = 送信

# Asked when a composer with something written is closed.
compose-save-title = この下書きを保存しますか？
compose-save-detail = 下書きに保存してあとで仕上げるか、入力した内容を破棄します。
compose-discard = 破棄
compose-cancel = キャンセル
compose-save-draft = 下書きを保存

# Notices and errors
compose-draft-discarded = 下書きを破棄しました
compose-desk-busy = 先にそのウインドウのメッセージを仕上げてから、こちらを戻してください。
compose-not-connected = そのアカウントはまだ接続されていません。しばらくしてからもう一度お試しください。
compose-sample-mode-drafts = サンプルモード：下書きは保存されません。
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = 下書きは保存されませんでした：{ $error }
compose-not-deleted = 下書きは削除されませんでした：{ $error }
compose-from-not-changed = 差出人は変更されませんでした：添付ファイルを読み込めませんでした（{ $error }）。
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = 「{ $subject }」に対応が必要です：{ $error }
compose-still-saving = その下書きはまだ保存中です。しばらくしてからもう一度お試しください。
compose-draft-deleted-elsewhere = この下書きは別のデバイスで削除されました。入力を続けると新しい下書きとして保存されます。
compose-draft-gone-on-send = 送信されませんでした：この下書きは別のデバイスで送信または削除されました。もう一度送信すると新しいメッセージとして送信されます。
compose-sent-elsewhere = このメッセージはすでに別のデバイスから送信されました。入力を続けると、変更は新しい下書きとして保存されます。

# The editor (a web page inside the composer).
compose-editor-source-placeholder = 署名のHTMLをペーストまたは入力
compose-editor-signature-tip = 署名を選択
compose-editor-signature-add = 署名を追加
compose-editor-signature-edited = 編集済み
compose-editor-quote-tip = 引用されたメッセージを表示
compose-editor-link-placeholder = リンクをペーストまたは入力して、{ $os ->
        [macos] return
       *[other] Enter
    }キーを押します
