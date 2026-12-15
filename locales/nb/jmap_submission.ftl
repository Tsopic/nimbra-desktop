jmap-submission-status = Leveringsstatus
jmap-submission-state = { $state ->
    [pending] Holdes av e-postserveren til det planlagte tidspunktet. Kan fortsatt avbrytes.
    [final] Frigitt av e-postserveren.
    [canceled] Avbrutt på e-postserveren.
    [unavailable] E-postserveren rapporterer ikke lenger meldingen. Den sendes aldri på nytt herfra: sjekk Sendt.
    [notSubmitted] E-postserveren tok aldri imot meldingen. Den ble ikke sendt.
   *[other] Venter på svar fra e-postserveren. Meldingen sendes ikke på nytt herfra i mellomtiden.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] levert
    [no] avvist
    [queued] i kø
   *[other] levering ikke rapportert
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Planlagt på denne enheten. Hold Nimbra åpent for å sende meldingen.
jmap-submission-uncertain = Sending fra denne enheten ble forsøkt, og meldingen kan ha blitt sendt. Det gjøres ikke flere forsøk: sjekk Sendt og avbryt deretter planleggingen.
jmap-submission-error = { $error }
jmap-submission-scheduled = Planlagt til { $when } på e-postserveren. Meldingen sendes selv om Nimbra er lukket.
jmap-submission-device = E-postserveren kunne ikke ta imot «{ $subject }» nå ({ $error }), så meldingen sendes fra denne enheten til planlagt tid. Hold Nimbra åpent.
jmap-submission-refused = «{ $subject }» ble ikke planlagt: { $error } Meldingen ligger i Utkast.
jmap-submission-unknown = Svaret fra e-postserveren for «{ $subject }» kom ikke frem. Meldingen sendes ikke på nytt herfra før serveren sier hva som skjedde med den.
jmap-submission-undelivered = «{ $subject }» ble sendt, men disse mottakerne avviste meldingen: { $recipients }
jmap-submission-kept = «{ $subject }» ble ikke sendt: planleggingen ble avbrutt på e-postserveren. Meldingen ligger i Utkast.
jmap-submission-unavailable = E-postserveren rapporterer ikke lenger «{ $subject }». Meldingen sendes ikke på nytt: sjekk Sendt.
jmap-submission-edit-held = Denne meldingen er planlagt på e-postserveren. Avbryt planleggingen for å redigere den, eller bruk Endre tidspunkt.
jmap-submission-may-have-sent = «{ $subject }» kan allerede være sendt. Sjekk Sendt og avbryt deretter planleggingen.
