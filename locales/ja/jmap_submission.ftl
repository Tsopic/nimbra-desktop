jmap-submission-status = 配信状況
jmap-submission-state = { $state ->
    [pending] 指定時刻までメールサーバーで保留されています。まだキャンセルできます。
    [final] メールサーバーから送出されました。
    [canceled] メールサーバーでキャンセルされました。
    [unavailable] メールサーバーから状態が報告されなくなりました。ここから再送信されることはありません。送信済みを確認してください。
    [notSubmitted] メールサーバーに受け付けられませんでした。送信されていません。
   *[other] メールサーバーの応答を待っています。その間、ここから再送信されることはありません。
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] 配信済み
    [no] 拒否
    [queued] 待機中
   *[other] 配信報告なし
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = このデバイスで送信予約されています。送信するにはNimbraを開いたままにしてください。
jmap-submission-uncertain = このデバイスから送信が試行され、送信済みの可能性があります。再試行されません。送信済みを確認してから、送信予約をキャンセルしてください。
jmap-submission-error = { $error }
jmap-submission-scheduled = メールサーバーで{ $when }に送信予約されています。Nimbraを閉じていても送信されます。
jmap-submission-device = メールサーバーが現在「{ $subject }」を受け付けられなかったため（{ $error }）、指定時刻にこのデバイスから送信されます。Nimbraを開いたままにしてください。
jmap-submission-refused = 「{ $subject }」を送信予約できませんでした：{ $error } 下書きにあります。
jmap-submission-unknown = 「{ $subject }」に対するメールサーバーの応答が届きませんでした。サーバーから処理結果が通知されるまで、ここから再送信されることはありません。
jmap-submission-undelivered = 「{ $subject }」を送信しましたが、次の受信者に拒否されました：{ $recipients }
jmap-submission-kept = 「{ $subject }」は送信されませんでした。メールサーバーで送信予約がキャンセルされました。下書きにあります。
jmap-submission-unavailable = メールサーバーから「{ $subject }」の状態が報告されなくなりました。再送信されません。送信済みを確認してください。
jmap-submission-edit-held = このメッセージはメールサーバーで送信予約されています。編集するには送信予約をキャンセルするか、「時刻を変更」を使ってください。
jmap-submission-may-have-sent = 「{ $subject }」は送信済みの可能性があります。送信済みを確認してから、送信予約をキャンセルしてください。
