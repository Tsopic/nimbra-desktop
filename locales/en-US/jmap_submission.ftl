jmap-submission-status = Delivery status
jmap-submission-state = { $state ->
    [pending] Held by the mail server until its time. It can still be cancelled.
    [final] Released by the mail server.
    [canceled] Cancelled on the mail server.
    [unavailable] The mail server no longer reports it. It is never sent again from here: check Sent.
    [notSubmitted] The mail server never took it. It was not sent.
   *[other] Waiting for the mail server's answer. It is not sent again from here meanwhile.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] delivered
    [no] refused
    [queued] queued
   *[other] delivery not reported
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Scheduled on this device. Keep Nimbra open to send it.
jmap-submission-uncertain = Sending it from this device was tried, and it may have gone out. It is not tried again: check Sent, then cancel the schedule.
jmap-submission-error = { $error }
jmap-submission-scheduled = Scheduled for { $when } on the mail server. It sends even with Nimbra closed.
jmap-submission-device = The mail server could not take “{ $subject }” right now ({ $error }), so it sends from this device at its time. Keep Nimbra open.
jmap-submission-refused = “{ $subject }” was not scheduled: { $error } It is in Drafts.
jmap-submission-unknown = The mail server's answer for “{ $subject }” did not arrive. It is not sent again from here until the server says what became of it.
jmap-submission-undelivered = “{ $subject }” was sent, but these recipients refused it: { $recipients }
jmap-submission-kept = “{ $subject }” was not sent: its schedule was cancelled on the mail server. It is in Drafts.
jmap-submission-unavailable = The mail server no longer reports “{ $subject }”. It is not sent again: check Sent.
jmap-submission-edit-held = This message is scheduled on the mail server. Cancel the schedule to edit it, or use Change time.
jmap-submission-may-have-sent = “{ $subject }” may already have been sent. Check Sent, then cancel the schedule.
