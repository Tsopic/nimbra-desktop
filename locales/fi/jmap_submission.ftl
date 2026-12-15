jmap-submission-status = Toimitustila
jmap-submission-state = { $state ->
    [pending] Postipalvelin säilyttää viestiä ajastettuun aikaan asti. Lähetyksen voi yhä perua.
    [final] Postipalvelin vapautti viestin lähetettäväksi.
    [canceled] Peruttu postipalvelimella.
    [unavailable] Postipalvelin ei enää ilmoita viestin tilaa. Sitä ei koskaan lähetetä uudelleen täältä: tarkista Lähetetyt.
    [notSubmitted] Postipalvelin ei koskaan vastaanottanut viestiä. Sitä ei lähetetty.
   *[other] Odotetaan postipalvelimen vastausta. Viestiä ei sillä välin lähetetä uudelleen täältä.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] toimitettu
    [no] hylätty
    [queued] jonossa
   *[other] toimitustietoa ei ilmoitettu
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Ajastettu tälle laitteelle. Pidä Nimbra auki viestin lähettämiseksi.
jmap-submission-uncertain = Lähetystä tältä laitteelta yritettiin, ja viesti on ehkä lähtenyt. Uutta yritystä ei tehdä: tarkista Lähetetyt ja peru sitten ajastus.
jmap-submission-error = { $error }
jmap-submission-scheduled = Ajastettu postipalvelimella ajankohtaan { $when }. Viesti lähetetään, vaikka Nimbra olisi suljettu.
jmap-submission-device = Postipalvelin ei voinut vastaanottaa viestiä ”{ $subject }” juuri nyt ({ $error }), joten se lähetetään tältä laitteelta ajastettuna aikana. Pidä Nimbra auki.
jmap-submission-refused = Viestiä ”{ $subject }” ei ajastettu: { $error } Se on Luonnoksissa.
jmap-submission-unknown = Postipalvelimen vastaus viestille ”{ $subject }” ei saapunut. Viestiä ei lähetetä uudelleen täältä ennen kuin palvelin kertoo, mitä sille tapahtui.
jmap-submission-undelivered = Viesti ”{ $subject }” lähetettiin, mutta nämä vastaanottajat hylkäsivät sen: { $recipients }
jmap-submission-kept = Viestiä ”{ $subject }” ei lähetetty: sen ajastus peruttiin postipalvelimella. Se on Luonnoksissa.
jmap-submission-unavailable = Postipalvelin ei enää ilmoita viestin ”{ $subject }” tilaa. Sitä ei lähetetä uudelleen: tarkista Lähetetyt.
jmap-submission-edit-held = Tämä viesti on ajastettu postipalvelimella. Peru ajastus, jos haluat muokata viestiä, tai valitse Muuta aikaa.
jmap-submission-may-have-sent = Viesti ”{ $subject }” on ehkä jo lähetetty. Tarkista Lähetetyt ja peru sitten ajastus.
