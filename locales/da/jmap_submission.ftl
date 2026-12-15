jmap-submission-status = Leveringsstatus
jmap-submission-state = { $state ->
    [pending] Tilbageholdes af mailserveren indtil det planlagte tidspunkt. Kan stadig annulleres.
    [final] Frigivet af mailserveren.
    [canceled] Annulleret på mailserveren.
    [unavailable] Mailserveren rapporterer ikke længere beskeden. Den sendes aldrig igen herfra. Kontroller Sendt.
    [notSubmitted] Mailserveren modtog aldrig beskeden. Den blev ikke sendt.
   *[other] Venter på mailserverens svar. Beskeden sendes ikke igen herfra i mellemtiden.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] leveret
    [no] afvist
    [queued] i kø
   *[other] levering ikke rapporteret
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Planlagt på denne enhed. Hold Nimbra åben for at sende den.
jmap-submission-uncertain = Afsendelse fra denne enhed blev forsøgt, og beskeden kan være sendt. Det forsøges ikke igen. Kontroller Sendt, og annuller derefter planlægningen.
jmap-submission-error = { $error }
jmap-submission-scheduled = Planlagt til { $when } på mailserveren. Sendes også, når Nimbra er lukket.
jmap-submission-device = Mailserveren kunne ikke modtage »{ $subject }« lige nu ({ $error }), så den sendes fra denne enhed på det planlagte tidspunkt. Hold Nimbra åben.
jmap-submission-refused = »{ $subject }« blev ikke planlagt: { $error } Den ligger i Kladder.
jmap-submission-unknown = Mailserverens svar for »{ $subject }« kom ikke frem. Den sendes ikke igen herfra, før serveren oplyser, hvad der skete med den.
jmap-submission-undelivered = »{ $subject }« blev sendt, men disse modtagere afviste den: { $recipients }
jmap-submission-kept = »{ $subject }« blev ikke sendt: Planlægningen blev annulleret på mailserveren. Den ligger i Kladder.
jmap-submission-unavailable = Mailserveren rapporterer ikke længere »{ $subject }«. Den sendes ikke igen. Kontroller Sendt.
jmap-submission-edit-held = Denne besked er planlagt på mailserveren. Annuller planlægningen for at redigere den, eller brug Skift tidspunkt.
jmap-submission-may-have-sent = »{ $subject }« kan allerede være sendt. Kontroller Sendt, og annuller derefter planlægningen.
