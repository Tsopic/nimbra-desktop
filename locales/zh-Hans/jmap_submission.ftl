jmap-submission-status = 投递状态
jmap-submission-state = { $state ->
    [pending] 邮件服务器会将邮件保留至预定时间。现在仍可取消。
    [final] 邮件服务器已放行邮件。
    [canceled] 已在邮件服务器上取消。
    [unavailable] 邮件服务器不再提供此邮件的状态。此设备不会再次发送，请查看“已发送”。
    [notSubmitted] 邮件服务器未接收此邮件。邮件未发送。
   *[other] 正在等待邮件服务器回应。在此期间，此设备不会再次发送。
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] 已投递
    [no] 已拒收
    [queued] 已排队
   *[other] 未提供投递状态
}
jmap-submission-reply = { $line }（{ $reply }）
jmap-submission-local = 已在此设备上安排发送。请保持 Nimbra 打开以便发送。
jmap-submission-uncertain = 此设备已尝试发送，邮件可能已发出。不会再次尝试。请查看“已发送”，然后取消定时发送。
jmap-submission-error = { $error }
jmap-submission-scheduled = 已在邮件服务器上安排于 { $when } 发送。即使关闭 Nimbra 也会发送。
jmap-submission-device = 邮件服务器暂时无法接收“{ $subject }”（{ $error }），届时将改由此设备发送。请保持 Nimbra 打开。
jmap-submission-refused = 未能为“{ $subject }”安排发送：{ $error }。邮件在“草稿”中。
jmap-submission-unknown = 未收到邮件服务器对“{ $subject }”的回应。在服务器确认处理结果前，此设备不会再次发送。
jmap-submission-undelivered = “{ $subject }”已发送，但以下收件人拒收了邮件：{ $recipients }
jmap-submission-kept = “{ $subject }”未发送。邮件服务器上的定时发送已取消。邮件在“草稿”中。
jmap-submission-unavailable = 邮件服务器不再提供“{ $subject }”的状态。不会再次发送，请查看“已发送”。
jmap-submission-edit-held = 此邮件已在邮件服务器上安排发送。要编辑，请先取消定时发送。也可以选取“更改时间”。
jmap-submission-may-have-sent = “{ $subject }”可能已发送。请查看“已发送”，然后取消定时发送。
