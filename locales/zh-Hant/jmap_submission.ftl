jmap-submission-status = 投遞狀態
jmap-submission-state = { $state ->
    [pending] 郵件伺服器會將郵件保留至預定時間。現在仍可取消。
    [final] 郵件伺服器已放行郵件。
    [canceled] 已在郵件伺服器上取消。
    [unavailable] 郵件伺服器不再提供此郵件的狀態。此裝置不會再次寄出，請查看「寄件備份」。
    [notSubmitted] 郵件伺服器未接收此郵件。郵件未寄出。
   *[other] 正在等待郵件伺服器回應。在此期間，此裝置不會再次寄出。
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] 已投遞
    [no] 已拒收
    [queued] 已加入佇列
   *[other] 未提供投遞狀態
}
jmap-submission-reply = { $line }（{ $reply }）
jmap-submission-local = 已在此裝置上排程寄送。請保持 Nimbra 打開以便寄出。
jmap-submission-uncertain = 此裝置已嘗試寄出，郵件可能已發出。不會再次嘗試。請查看「寄件備份」，然後取消排程寄送。
jmap-submission-error = { $error }
jmap-submission-scheduled = 已在郵件伺服器上安排於 { $when } 寄出。即使關閉 Nimbra 也會寄出。
jmap-submission-device = 郵件伺服器暫時無法接收「{ $subject }」（{ $error }），屆時將改由此裝置寄出。請保持 Nimbra 打開。
jmap-submission-refused = 未能為「{ $subject }」排程寄送：{ $error }。郵件在「草稿」中。
jmap-submission-unknown = 未收到郵件伺服器對「{ $subject }」的回應。在伺服器確認處理結果前，此裝置不會再次寄出。
jmap-submission-undelivered = 「{ $subject }」已寄出，但以下收件人拒收了郵件：{ $recipients }
jmap-submission-kept = 「{ $subject }」未寄出。郵件伺服器上的排程寄送已取消。郵件在「草稿」中。
jmap-submission-unavailable = 郵件伺服器不再提供「{ $subject }」的狀態。不會再次寄出，請查看「寄件備份」。
jmap-submission-edit-held = 此郵件已在郵件伺服器上排程寄送。要編輯，請先取消排程寄送。也可以選取「變更時間」。
jmap-submission-may-have-sent = 「{ $subject }」可能已寄出。請查看「寄件備份」，然後取消排程寄送。
