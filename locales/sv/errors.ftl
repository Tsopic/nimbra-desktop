# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du är offline. Nimbra kommer ikapp när anslutningen är tillbaka.
errors-signed-out = Din inloggning har gått ut
errors-rate-limited = Gmail är upptaget just nu (för många förfrågningar). Försök igen om en minut.
errors-busy = E-postservern är upptagen. Försök igen om en stund.
errors-may-have-arrived = Gmails svar kom inte fram. Kontrollera anslutningen.
errors-draft-gone = Utkastet finns inte längre i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud behöver ett appspecifikt lösenord här, inte lösenordet till ditt Apple-konto.
       *[other] { $name } behöver ett applösenord här, inte kontots eget lösenord.
    }
errors-auth-failed = Servern godtog inte användarnamnet eller lösenordet.
errors-needs-full-access = Att radera permanent kräver ytterligare en behörighet från Google.
errors-needs-consent = Logga in på Microsoft igen för att visa kontots bild.
errors-alias-not-an-address = Det är ingen e-postadress.
errors-alias-own-address = Det är kontots egen adress.
errors-alias-already-there = Den adressen finns redan.
# A background request stopped because what started it was paused.
errors-held = en bakgrundsförfrågan fick vänta
