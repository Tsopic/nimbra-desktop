jmap-submission-status = Stato del recapito
jmap-submission-state = { $state ->
    [pending] Trattenuto dal server di posta fino all’ora prevista. Può ancora essere annullato.
    [final] Rilasciato dal server di posta.
    [canceled] Annullato sul server di posta.
    [unavailable] Il server di posta non lo segnala più. Non verrà mai reinviato da qui: controlla la Posta inviata.
    [notSubmitted] Il server di posta non lo ha mai accettato. Non è stato inviato.
   *[other] In attesa della risposta del server di posta. Nel frattempo non verrà reinviato da qui.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] recapitato
    [no] rifiutato
    [queued] in coda
   *[other] recapito non segnalato
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Programmato su questo dispositivo. Tieni Nimbra aperto per inviarlo.
jmap-submission-uncertain = È stato tentato l’invio da questo dispositivo e potrebbe essere riuscito. Non verrà ripetuto: controlla la Posta inviata, poi annulla la programmazione.
jmap-submission-error = { $error }
jmap-submission-scheduled = Programmato per { $when } sul server di posta. Verrà inviato anche con Nimbra chiuso.
jmap-submission-device = Il server di posta non ha potuto accettare “{ $subject }” ora ({ $error }), quindi verrà inviato da questo dispositivo all’ora prevista. Tieni Nimbra aperto.
jmap-submission-refused = “{ $subject }” non è stato programmato: { $error } Si trova nelle Bozze.
jmap-submission-unknown = La risposta del server di posta per “{ $subject }” non è arrivata. Non verrà reinviato da qui finché il server non ne comunica l’esito.
jmap-submission-undelivered = “{ $subject }” è stato inviato, ma questi destinatari lo hanno rifiutato: { $recipients }
jmap-submission-kept = “{ $subject }” non è stato inviato: la programmazione è stata annullata sul server di posta. Si trova nelle Bozze.
jmap-submission-unavailable = Il server di posta non segnala più “{ $subject }”. Non verrà reinviato: controlla la Posta inviata.
jmap-submission-edit-held = Questo messaggio è programmato sul server di posta. Annulla la programmazione per modificarlo oppure usa Cambia ora.
jmap-submission-may-have-sent = “{ $subject }” potrebbe essere già stato inviato. Controlla la Posta inviata, poi annulla la programmazione.
