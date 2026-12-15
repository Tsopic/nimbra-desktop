jmap-submission-status = État de la remise
jmap-submission-state = { $state ->
    [pending] Conservé par le serveur de messagerie jusqu’à l’heure prévue. L’envoi peut encore être annulé.
    [final] Libéré par le serveur de messagerie.
    [canceled] Annulé sur le serveur de messagerie.
    [unavailable] Le serveur de messagerie ne le signale plus. Il ne sera jamais renvoyé depuis cet appareil : vérifiez les messages envoyés.
    [notSubmitted] Le serveur de messagerie ne l’a jamais accepté. Il n’a pas été envoyé.
   *[other] En attente de la réponse du serveur de messagerie. Aucun nouvel envoi depuis cet appareil pendant ce temps.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] remis
    [no] refusé
    [queued] en file d’attente
   *[other] remise non signalée
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Programmé sur cet appareil. Gardez Nimbra ouvert pour l’envoyer.
jmap-submission-uncertain = Un envoi depuis cet appareil a été tenté et a peut-être abouti. Aucune nouvelle tentative : vérifiez les messages envoyés, puis annulez la programmation.
jmap-submission-error = { $error }
jmap-submission-scheduled = Programmé pour { $when } sur le serveur de messagerie. L’envoi aura lieu même si Nimbra est fermé.
jmap-submission-device = Le serveur de messagerie n’a pas pu accepter « { $subject } » pour le moment ({ $error }). L’envoi se fera donc depuis cet appareil à l’heure prévue. Gardez Nimbra ouvert.
jmap-submission-refused = « { $subject } » n’a pas été programmé : { $error } Il se trouve dans les brouillons.
jmap-submission-unknown = La réponse du serveur de messagerie pour « { $subject } » n’est pas arrivée. Aucun nouvel envoi depuis cet appareil tant que le serveur n’en a pas précisé le sort.
jmap-submission-undelivered = « { $subject } » a été envoyé, mais ces destinataires l’ont refusé : { $recipients }
jmap-submission-kept = « { $subject } » n’a pas été envoyé : sa programmation a été annulée sur le serveur de messagerie. Il se trouve dans les brouillons.
jmap-submission-unavailable = Le serveur de messagerie ne signale plus « { $subject } ». Aucun nouvel envoi : vérifiez les messages envoyés.
jmap-submission-edit-held = Ce message est programmé sur le serveur de messagerie. Annulez la programmation pour le modifier, ou utilisez Modifier l’heure.
jmap-submission-may-have-sent = « { $subject } » a peut-être déjà été envoyé. Vérifiez les messages envoyés, puis annulez la programmation.
