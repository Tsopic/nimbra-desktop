jmap-submission-status = Gjendja e dorëzimit
jmap-submission-state = { $state ->
    [pending] Mbahet nga serveri i postës deri në orën e caktuar. Ende mund të anulohet.
    [final] U lëshua nga serveri i postës.
    [canceled] U anulua në serverin e postës.
    [unavailable] Serveri i postës nuk e raporton më. Nuk do të dërgohet sërish nga këtu: kontrolloni Të dërguarat.
    [notSubmitted] Serveri i postës nuk e mori kurrë. Nuk u dërgua.
   *[other] Po pritet përgjigjja e serverit të postës. Ndërkohë nuk do të dërgohet sërish nga këtu.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] u dorëzua
    [no] u refuzua
    [queued] në radhë
   *[other] dorëzimi nuk është raportuar
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Planifikuar në këtë pajisje. Mbajeni Nimbra-n hapur për ta dërguar.
jmap-submission-uncertain = U provua dërgimi nga kjo pajisje dhe mesazhi mund të jetë dërguar. Nuk do të provohet sërish: kontrolloni Të dërguarat, pastaj anuloni planifikimin.
jmap-submission-error = { $error }
jmap-submission-scheduled = Planifikuar për { $when } në serverin e postës. Dërgohet edhe kur Nimbra është e mbyllur.
jmap-submission-device = Serveri i postës nuk mundi ta merrte “{ $subject }” tani ({ $error }), prandaj do të dërgohet nga kjo pajisje në orën e caktuar. Mbajeni Nimbra-n hapur.
jmap-submission-refused = “{ $subject }” nuk u planifikua: { $error } Ndodhet te Skicat.
jmap-submission-unknown = Përgjigjja e serverit të postës për “{ $subject }” nuk mbërriti. Nuk do të dërgohet sërish nga këtu derisa serveri të tregojë çfarë ndodhi me të.
jmap-submission-undelivered = “{ $subject }” u dërgua, por këta marrës e refuzuan: { $recipients }
jmap-submission-kept = “{ $subject }” nuk u dërgua: planifikimi u anulua në serverin e postës. Ndodhet te Skicat.
jmap-submission-unavailable = Serveri i postës nuk e raporton më “{ $subject }”. Nuk do të dërgohet sërish: kontrolloni Të dërguarat.
jmap-submission-edit-held = Ky mesazh është planifikuar në serverin e postës. Anuloni planifikimin për ta ndryshuar, ose përdorni Ndrysho orën.
jmap-submission-may-have-sent = “{ $subject }” mund të jetë dërguar tashmë. Kontrolloni Të dërguarat, pastaj anuloni planifikimin.
