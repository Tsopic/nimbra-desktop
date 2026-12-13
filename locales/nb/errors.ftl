# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du er frakoblet. Nimbra tar det igjen når tilkoblingen er tilbake.
errors-signed-out = Påloggingen din er utløpt
errors-rate-limited = Gmail er opptatt akkurat nå (for mange forespørsler). Prøv igjen om et minutt.
errors-busy = E-postserveren er opptatt. Prøv igjen om litt.
errors-may-have-arrived = Svaret fra Gmail kom ikke frem. Sjekk tilkoblingen.
errors-draft-gone = Det utkastet finnes ikke lenger i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud trenger et appspesifikt passord her, ikke passordet til Apple-kontoen din.
       *[other] { $name } trenger et app-passord her, ikke kontoens eget passord.
    }
errors-auth-failed = Tjeneren godtok ikke brukernavnet eller passordet.
errors-needs-full-access = Permanent sletting krever én tillatelse til fra Google.
errors-needs-consent = Logg på Microsoft igjen for å vise bildet til kontoen.
errors-alias-not-an-address = Det er ikke en e-postadresse.
errors-alias-own-address = Det er kontoens egen adresse.
errors-alias-already-there = Den adressen er der allerede.
# A background request stopped because what started it was paused.
errors-held = en bakgrunnsforespørsel ga plass
