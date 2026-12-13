# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jesteś offline. Nimbra nadrobi zaległości, gdy połączenie wróci.
errors-signed-out = Twoje logowanie wygasło
errors-rate-limited = Gmail jest teraz zajęty (zbyt wiele żądań). Spróbuj ponownie za minutę.
errors-busy = Serwer poczty jest teraz zajęty. Spróbuj ponownie za chwilę.
errors-may-have-arrived = Odpowiedź Gmaila nie dotarła. Sprawdź połączenie.
errors-draft-gone = Tej wersji roboczej nie ma już w Gmailu.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud wymaga tu hasła dla aplikacji, a nie hasła do Konta Apple.
       *[other] { $name } wymaga tu hasła aplikacji, a nie hasła do samego konta.
    }
errors-auth-failed = Serwer nie zaakceptował nazwy użytkownika lub hasła.
errors-needs-full-access = Trwałe usuwanie wymaga jeszcze jednego uprawnienia od Google.
errors-needs-consent = Zaloguj się ponownie do Microsoftu, aby pokazać zdjęcie konta.
errors-alias-not-an-address = To nie jest adres e-mail.
errors-alias-own-address = To jest własny adres tego konta.
errors-alias-already-there = Ten adres już tu jest.
# A background request stopped because what started it was paused.
errors-held = żądanie w tle ustąpiło
