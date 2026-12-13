# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = You’re offline. Nimbra will catch up when the connection is back.
errors-signed-out = Your sign-in has expired
errors-rate-limited = Gmail is busy right now (too many requests). Try again in a minute.
# A JMAP request that waited too long for one of the account’s request slots: nothing
# was changed, and it is tried again by itself where it can be.
errors-busy = The mail server is busy. Try again in a moment.
errors-may-have-arrived = Gmail’s answer did not arrive. Check your connection.
errors-draft-gone = That draft is no longer in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud needs an app-specific password here, not your Apple Account password.
       *[other] { $name } needs an app password here, not the account’s own password.
    }
errors-auth-failed = The server did not accept the user name or password.
errors-needs-full-access = Deleting permanently needs one more permission from Google.
errors-needs-consent = Sign in to Microsoft again to show the account's photo.
errors-alias-not-an-address = That is not an email address.
errors-alias-own-address = That is the account’s own address.
errors-alias-already-there = That address is already there.
# A background request stopped because what started it was paused.
errors-held = a background request gave way
