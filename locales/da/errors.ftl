# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du er offline. Nimbra indhenter det, når forbindelsen er tilbage.
errors-signed-out = Dit login er udløbet
errors-rate-limited = Gmail har travlt lige nu (for mange forespørgsler). Prøv igen om et minut.
errors-busy = Mailserveren har travlt. Prøv igen om lidt.
errors-may-have-arrived = Gmails svar kom ikke frem. Tjek din forbindelse.
errors-draft-gone = Den kladde findes ikke længere i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud kræver en app-specifik adgangskode her, ikke adgangskoden til din Apple-konto.
       *[other] { $name } kræver en app-adgangskode her, ikke kontoens egen adgangskode.
    }
errors-auth-failed = Serveren godtog ikke brugernavnet eller adgangskoden.
errors-needs-full-access = Permanent sletning kræver én tilladelse mere fra Google.
errors-needs-consent = Log ind hos Microsoft igen for at vise kontoens billede.
errors-alias-not-an-address = Det er ikke en e-mailadresse.
errors-alias-own-address = Det er kontoens egen adresse.
errors-alias-already-there = Den adresse er der allerede.
# A background request stopped because what started it was paused.
errors-held = en baggrundsforespørgsel veg pladsen
