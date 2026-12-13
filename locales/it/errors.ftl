# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sei offline. Nimbra si aggiornerà quando torna la connessione.
errors-signed-out = Il tuo accesso è scaduto
errors-rate-limited = Gmail è occupato in questo momento (troppe richieste). Riprova tra un minuto.
errors-busy = Il server di posta è occupato. Riprova tra un momento.
errors-may-have-arrived = La risposta di Gmail non è arrivata. Controlla la connessione.
errors-draft-gone = Quella bozza non è più in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Qui iCloud richiede una password specifica per l’app, non la password dell’Account Apple.
       *[other] Qui { $name } richiede una password per le app, non la password dell’account.
    }
errors-auth-failed = Il server non ha accettato il nome utente o la password.
errors-needs-full-access = Per eliminare definitivamente serve un’altra autorizzazione da Google.
errors-needs-consent = Accedi di nuovo a Microsoft per mostrare la foto dell’account.
errors-alias-not-an-address = Questo non è un indirizzo email.
errors-alias-own-address = Questo è l’indirizzo dell’account stesso.
errors-alias-already-there = Questo indirizzo c’è già.
# A background request stopped because what started it was paused.
errors-held = una richiesta in background ha ceduto il passo
