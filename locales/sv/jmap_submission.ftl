jmap-submission-status = Leveransstatus
jmap-submission-state = { $state ->
    [pending] Hålls kvar av e-postservern till den schemalagda tiden. Det går fortfarande att avbryta.
    [final] Släppt av e-postservern.
    [canceled] Avbrutet på e-postservern.
    [unavailable] E-postservern rapporterar inte längre meddelandet. Det skickas aldrig igen härifrån: kontrollera Skickat.
    [notSubmitted] E-postservern tog aldrig emot meddelandet. Det skickades inte.
   *[other] Väntar på e-postserverns svar. Meddelandet skickas inte igen härifrån under tiden.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] levererat
    [no] avvisat
    [queued] köat
   *[other] leverans inte rapporterad
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Schemalagt på den här enheten. Håll Nimbra öppet för att skicka det.
jmap-submission-uncertain = Ett försök att skicka från den här enheten gjordes och meddelandet kan ha skickats. Inga fler försök görs: kontrollera Skickat och avbryt sedan schemaläggningen.
jmap-submission-error = { $error }
jmap-submission-scheduled = Schemalagt till { $when } på e-postservern. Det skickas även när Nimbra är stängt.
jmap-submission-device = E-postservern kunde inte ta emot ”{ $subject }” just nu ({ $error }), så det skickas från den här enheten vid den schemalagda tiden. Håll Nimbra öppet.
jmap-submission-refused = ”{ $subject }” schemalades inte: { $error } Det finns i Utkast.
jmap-submission-unknown = E-postserverns svar för ”{ $subject }” kom inte fram. Det skickas inte igen härifrån förrän servern meddelar vad som hände med det.
jmap-submission-undelivered = ”{ $subject }” skickades men följande mottagare avvisade det: { $recipients }
jmap-submission-kept = ”{ $subject }” skickades inte: schemaläggningen avbröts på e-postservern. Det finns i Utkast.
jmap-submission-unavailable = E-postservern rapporterar inte längre ”{ $subject }”. Det skickas inte igen: kontrollera Skickat.
jmap-submission-edit-held = Meddelandet är schemalagt på e-postservern. Avbryt schemaläggningen för att redigera det eller använd Ändra tid.
jmap-submission-may-have-sent = ”{ $subject }” kan redan ha skickats. Kontrollera Skickat och avbryt sedan schemaläggningen.
