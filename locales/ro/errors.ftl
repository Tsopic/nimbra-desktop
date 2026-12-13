# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sunteți offline. Nimbra recuperează când revine conexiunea.
errors-signed-out = Autentificarea a expirat
errors-rate-limited = Gmail e ocupat acum (prea multe cereri). Încercați din nou peste un minut.
errors-busy = Serverul de e-mail este ocupat. Încercați din nou peste câteva momente.
errors-may-have-arrived = Răspunsul de la Gmail nu a sosit. Verificați conexiunea.
errors-draft-gone = Ciorna nu mai este în Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud cere aici o parolă specifică aplicației, nu parola contului Apple.
       *[other] { $name } cere aici o parolă de aplicație, nu parola contului.
    }
errors-auth-failed = Serverul nu a acceptat numele de utilizator sau parola.
errors-needs-full-access = Ștergerea definitivă cere încă o permisiune de la Google.
errors-needs-consent = Conectați-vă din nou la Microsoft pentru a afișa poza contului.
errors-alias-not-an-address = Aceasta nu este o adresă de e-mail.
errors-alias-own-address = Aceasta este chiar adresa contului.
errors-alias-already-there = Adresa există deja.
# A background request stopped because what started it was paused.
errors-held = o cerere în fundal a cedat locul
