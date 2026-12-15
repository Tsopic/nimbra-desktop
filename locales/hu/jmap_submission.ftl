jmap-submission-status = Kézbesítési állapot
jmap-submission-state = { $state ->
    [pending] A levelezőkiszolgáló a megadott időpontig visszatartja. Még visszavonható.
    [final] A levelezőkiszolgáló továbbengedte.
    [canceled] Visszavonva a levelezőkiszolgálón.
    [unavailable] A levelezőkiszolgáló már nem jelzi. Innen többé nem lesz elküldve: ellenőrizze az Elküldötteket.
    [notSubmitted] A levelezőkiszolgáló soha nem vette át. Nem lett elküldve.
   *[other] Várakozás a levelezőkiszolgáló válaszára. Addig innen nem lesz újra elküldve.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] kézbesítve
    [no] elutasítva
    [queued] sorban áll
   *[other] a kézbesítés nincs jelezve
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Ezen az eszközön ütemezve. A küldéshez tartsa nyitva a Nimbrát.
jmap-submission-uncertain = Az eszköz megpróbálta elküldeni, és lehet, hogy el is ment. Nem próbálkozik újra: ellenőrizze az Elküldötteket, majd törölje az ütemezést.
jmap-submission-error = { $error }
jmap-submission-scheduled = Ütemezve a levelezőkiszolgálón erre: { $when }. Bezárt Nimbra mellett is el lesz küldve.
jmap-submission-device = A levelezőkiszolgáló most nem tudta átvenni ezt: „{ $subject }” ({ $error }), ezért a megadott időben erről az eszközről lesz elküldve. Tartsa nyitva a Nimbrát.
jmap-submission-refused = „{ $subject }” nem lett ütemezve: { $error } A Piszkozatokban található.
jmap-submission-unknown = Nem érkezett meg a levelezőkiszolgáló válasza erről: „{ $subject }”. Innen nem lesz újra elküldve, amíg a kiszolgáló nem jelzi, mi történt vele.
jmap-submission-undelivered = „{ $subject }” el lett küldve, de ezek a címzettek elutasították: { $recipients }
jmap-submission-kept = „{ $subject }” nem lett elküldve: az ütemezést visszavonták a levelezőkiszolgálón. A Piszkozatokban található.
jmap-submission-unavailable = A levelezőkiszolgáló már nem jelzi ezt: „{ $subject }”. Nem lesz újra elküldve: ellenőrizze az Elküldötteket.
jmap-submission-edit-held = Ez az üzenet a levelezőkiszolgálón van ütemezve. Szerkesztéshez törölje az ütemezést, vagy használja az Időpont módosítását.
jmap-submission-may-have-sent = „{ $subject }” már el lehet küldve. Ellenőrizze az Elküldötteket, majd törölje az ütemezést.
