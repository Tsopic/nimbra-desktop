jmap-submission-status = Stav doručení
jmap-submission-state = { $state ->
    [pending] Poštovní server ji zadržuje do naplánovaného času. Stále ji lze zrušit.
    [final] Poštovní server ji uvolnil k odeslání.
    [canceled] Zrušeno na poštovním serveru.
    [unavailable] Poštovní server ji již neuvádí. Odtud se znovu neodešle: zkontroluj Odeslané.
    [notSubmitted] Poštovní server ji nikdy nepřevzal. Nebyla odeslána.
   *[other] Čeká se na odpověď poštovního serveru. Mezitím se odtud znovu neodešle.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] doručeno
    [no] odmítnuto
    [queued] ve frontě
   *[other] doručení neohlášeno
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Naplánováno na tomto zařízení. Pro odeslání nech Nimbru otevřenou.
jmap-submission-uncertain = Proběhl pokus o odeslání z tohoto zařízení a zpráva už mohla odejít. Pokus se nebude opakovat: zkontroluj Odeslané a pak zruš naplánování.
jmap-submission-error = { $error }
jmap-submission-scheduled = Naplánováno na { $when } na poštovním serveru. Odešle se i se zavřenou Nimbrou.
jmap-submission-device = Poštovní server teď nemohl převzít „{ $subject }“ ({ $error }), proto se zpráva odešle v určený čas z tohoto zařízení. Nech Nimbru otevřenou.
jmap-submission-refused = „{ $subject }“ se nepodařilo naplánovat: { $error } Zpráva je v Konceptech.
jmap-submission-unknown = Odpověď poštovního serveru pro „{ $subject }“ nedorazila. Zpráva se odtud znovu neodešle, dokud server neoznámí, co se s ní stalo.
jmap-submission-undelivered = „{ $subject }“ byla odeslána, ale tito příjemci ji odmítli: { $recipients }
jmap-submission-kept = „{ $subject }“ nebyla odeslána: naplánování bylo na poštovním serveru zrušeno. Zpráva je v Konceptech.
jmap-submission-unavailable = Poštovní server již „{ $subject }“ neuvádí. Zpráva se znovu neodešle: zkontroluj Odeslané.
jmap-submission-edit-held = Tato zpráva je naplánována na poštovním serveru. Pro úpravu zruš naplánování nebo použij Změnit čas.
jmap-submission-may-have-sent = „{ $subject }“ již mohla být odeslána. Zkontroluj Odeslané a pak zruš naplánování.
