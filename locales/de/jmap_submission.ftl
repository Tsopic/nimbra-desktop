jmap-submission-status = Zustellstatus
jmap-submission-state = { $state ->
    [pending] Wird bis zum geplanten Zeitpunkt auf dem Mailserver zurückgehalten. Kann noch abgebrochen werden.
    [final] Vom Mailserver freigegeben.
    [canceled] Auf dem Mailserver abgebrochen.
    [unavailable] Der Mailserver meldet die Nachricht nicht mehr. Sie wird von hier nie erneut gesendet. Prüfe „Gesendet“.
    [notSubmitted] Der Mailserver hat die Nachricht nie angenommen. Sie wurde nicht gesendet.
   *[other] Warte auf die Antwort des Mailservers. Bis dahin wird die Nachricht von hier nicht erneut gesendet.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] zugestellt
    [no] abgelehnt
    [queued] eingereiht
   *[other] Zustellung nicht gemeldet
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Auf diesem Gerät geplant. Lass Nimbra zum Senden geöffnet.
jmap-submission-uncertain = Das Senden von diesem Gerät wurde versucht und die Nachricht wurde möglicherweise gesendet. Es wird nicht erneut versucht. Prüfe „Gesendet“ und hebe dann die Planung auf.
jmap-submission-error = { $error }
jmap-submission-scheduled = Auf dem Mailserver für { $when } geplant. Wird auch bei geschlossenem Nimbra gesendet.
jmap-submission-device = Der Mailserver konnte „{ $subject }“ gerade nicht annehmen ({ $error }). Die Nachricht wird daher zum geplanten Zeitpunkt von diesem Gerät gesendet. Lass Nimbra geöffnet.
jmap-submission-refused = „{ $subject }“ wurde nicht geplant: { $error } Die Nachricht liegt in „Entwürfe“.
jmap-submission-unknown = Die Antwort des Mailservers für „{ $subject }“ ist nicht eingetroffen. Die Nachricht wird von hier nicht erneut gesendet, bis der Server ihren Status meldet.
jmap-submission-undelivered = „{ $subject }“ wurde gesendet, aber diese Empfänger haben die Nachricht abgelehnt: { $recipients }
jmap-submission-kept = „{ $subject }“ wurde nicht gesendet: Die Planung wurde auf dem Mailserver aufgehoben. Die Nachricht liegt in „Entwürfe“.
jmap-submission-unavailable = Der Mailserver meldet „{ $subject }“ nicht mehr. Die Nachricht wird nicht erneut gesendet. Prüfe „Gesendet“.
jmap-submission-edit-held = Diese Nachricht ist auf dem Mailserver geplant. Hebe die Planung zum Bearbeiten auf oder nutze „Zeit ändern“.
jmap-submission-may-have-sent = „{ $subject }“ wurde möglicherweise bereits gesendet. Prüfe „Gesendet“ und hebe dann die Planung auf.
