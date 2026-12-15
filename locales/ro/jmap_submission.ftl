jmap-submission-status = Starea livrării
jmap-submission-state = { $state ->
    [pending] Păstrat de serverul de e-mail până la ora programată. Încă poate fi anulat.
    [final] Eliberat de serverul de e-mail.
    [canceled] Anulat pe serverul de e-mail.
    [unavailable] Serverul de e-mail nu îl mai raportează. Nu va fi retrimis niciodată de aici: verifică mesajele trimise.
    [notSubmitted] Serverul de e-mail nu l-a acceptat niciodată. Nu a fost trimis.
   *[other] Se așteaptă răspunsul serverului de e-mail. Între timp, nu va fi retrimis de aici.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] livrat
    [no] refuzat
    [queued] în coadă
   *[other] livrare neraportată
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Programat pe acest dispozitiv. Ține Nimbra deschis pentru a-l trimite.
jmap-submission-uncertain = S-a încercat trimiterea de pe acest dispozitiv și este posibil să fi reușit. Nu se va încerca din nou: verifică mesajele trimise, apoi anulează programarea.
jmap-submission-error = { $error }
jmap-submission-scheduled = Programat pentru { $when } pe serverul de e-mail. Va fi trimis chiar dacă Nimbra este închis.
jmap-submission-device = Serverul de e-mail nu a putut accepta „{ $subject }” acum ({ $error }), așa că va fi trimis de pe acest dispozitiv la ora programată. Ține Nimbra deschis.
jmap-submission-refused = „{ $subject }” nu a fost programat: { $error } Se află în Ciorne.
jmap-submission-unknown = Răspunsul serverului de e-mail pentru „{ $subject }” nu a sosit. Nu va fi retrimis de aici până când serverul nu comunică ce s-a întâmplat cu el.
jmap-submission-undelivered = „{ $subject }” a fost trimis, dar acești destinatari l-au refuzat: { $recipients }
jmap-submission-kept = „{ $subject }” nu a fost trimis: programarea a fost anulată pe serverul de e-mail. Se află în Ciorne.
jmap-submission-unavailable = Serverul de e-mail nu mai raportează „{ $subject }”. Nu va fi retrimis: verifică mesajele trimise.
jmap-submission-edit-held = Acest mesaj este programat pe serverul de e-mail. Anulează programarea pentru a-l edita sau folosește Schimbă ora.
jmap-submission-may-have-sent = Este posibil ca „{ $subject }” să fi fost deja trimis. Verifică mesajele trimise, apoi anulează programarea.
