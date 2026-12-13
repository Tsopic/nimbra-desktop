# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du bist offline. Nimbra holt alles nach, sobald die Verbindung wieder da ist.
errors-signed-out = Deine Anmeldung ist abgelaufen
errors-rate-limited = Gmail ist gerade ausgelastet (zu viele Anfragen). Versuch es in einer Minute erneut.
errors-busy = Der Mailserver ist gerade ausgelastet. Versuch es gleich noch einmal.
errors-may-have-arrived = Die Antwort von Gmail ist nicht angekommen. Prüfe deine Verbindung.
errors-draft-gone = Dieser Entwurf ist nicht mehr in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud braucht hier ein app-spezifisches Passwort, nicht das Passwort deines Apple Accounts.
       *[other] { $name } braucht hier ein App-Passwort, nicht das eigentliche Passwort des Kontos.
    }
errors-auth-failed = Der Server hat den Benutzernamen oder das Passwort nicht akzeptiert.
errors-needs-full-access = Zum endgültigen Löschen braucht es noch eine Berechtigung von Google.
errors-needs-consent = Melde dich erneut bei Microsoft an, um das Foto des Kontos anzuzeigen.
errors-alias-not-an-address = Das ist keine E-Mail-Adresse.
errors-alias-own-address = Das ist die eigene Adresse des Kontos.
errors-alias-already-there = Diese Adresse ist schon vorhanden.
# A background request stopped because what started it was paused.
errors-held = eine Hintergrundanfrage hat Platz gemacht
