# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Je bent offline. Nimbra haalt alles in zodra de verbinding terug is.
errors-signed-out = Je inlog is verlopen
errors-rate-limited = Gmail is nu even druk (te veel verzoeken). Probeer het over een minuut opnieuw.
errors-busy = De mailserver is even druk. Probeer het zo opnieuw.
errors-may-have-arrived = Het antwoord van Gmail kwam niet aan. Controleer je verbinding.
errors-draft-gone = Dat concept staat niet meer in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud heeft hier een appspecifiek wachtwoord nodig, niet het wachtwoord van je Apple Account.
       *[other] { $name } heeft hier een appwachtwoord nodig, niet het wachtwoord van het account zelf.
    }
errors-auth-failed = De server accepteerde de gebruikersnaam of het wachtwoord niet.
errors-needs-full-access = Definitief verwijderen vraagt nog één toestemming van Google.
errors-needs-consent = Log opnieuw in bij Microsoft om de foto van het account te tonen.
errors-alias-not-an-address = Dat is geen e-mailadres.
errors-alias-own-address = Dat is het eigen adres van het account.
errors-alias-already-there = Dat adres staat er al.
# A background request stopped because what started it was paused.
errors-held = een verzoek op de achtergrond maakte plaats
