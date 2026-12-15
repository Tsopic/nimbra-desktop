jmap-submission-status = Bezorgstatus
jmap-submission-state = { $state ->
    [pending] Wordt tot het geplande tijdstip door de mailserver vastgehouden. Annuleren is nog mogelijk.
    [final] Vrijgegeven door de mailserver.
    [canceled] Geannuleerd op de mailserver.
    [unavailable] De mailserver meldt dit bericht niet meer. Het wordt hiervandaan nooit opnieuw verstuurd. Controleer Verstuurd.
    [notSubmitted] De mailserver heeft het bericht nooit aangenomen. Het is niet verstuurd.
   *[other] Wachten op antwoord van de mailserver. Het bericht wordt ondertussen hiervandaan niet opnieuw verstuurd.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] bezorgd
    [no] geweigerd
    [queued] in wachtrij
   *[other] bezorging niet gemeld
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Gepland op dit apparaat. Houd Nimbra open om het te versturen.
jmap-submission-uncertain = Er is geprobeerd het bericht vanaf dit apparaat te versturen en het is mogelijk verstuurd. Er volgt geen nieuwe poging. Controleer Verstuurd en annuleer dan de planning.
jmap-submission-error = { $error }
jmap-submission-scheduled = Gepland voor { $when } op de mailserver. Wordt ook verstuurd als Nimbra gesloten is.
jmap-submission-device = De mailserver kon ‘{ $subject }’ nu niet aannemen ({ $error }). Het wordt daarom op het geplande tijdstip vanaf dit apparaat verstuurd. Houd Nimbra open.
jmap-submission-refused = ‘{ $subject }’ is niet gepland: { $error } Het staat in Concepten.
jmap-submission-unknown = Het antwoord van de mailserver voor ‘{ $subject }’ is niet aangekomen. Het wordt hiervandaan niet opnieuw verstuurd totdat de server meldt wat ermee is gebeurd.
jmap-submission-undelivered = ‘{ $subject }’ is verstuurd, maar deze ontvangers hebben het geweigerd: { $recipients }
jmap-submission-kept = ‘{ $subject }’ is niet verstuurd: de planning is op de mailserver geannuleerd. Het staat in Concepten.
jmap-submission-unavailable = De mailserver meldt ‘{ $subject }’ niet meer. Het wordt niet opnieuw verstuurd. Controleer Verstuurd.
jmap-submission-edit-held = Dit bericht is gepland op de mailserver. Annuleer de planning om het te bewerken of gebruik Wijzig tijd.
jmap-submission-may-have-sent = ‘{ $subject }’ is mogelijk al verstuurd. Controleer Verstuurd en annuleer dan de planning.
