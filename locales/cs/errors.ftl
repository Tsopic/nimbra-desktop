# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jsi offline. Nimbra vše dožene, až bude připojení zpět.
errors-signed-out = Tvé přihlášení vypršelo
errors-rate-limited = Gmail je teď zaneprázdněný (příliš mnoho požadavků). Zkus to znovu za minutu.
errors-busy = Poštovní server je teď zaneprázdněný. Zkus to znovu za chvíli.
errors-may-have-arrived = Odpověď od Gmailu nedorazila. Zkontroluj připojení.
errors-draft-gone = Tento koncept už v Gmailu není.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud tu vyžaduje heslo pro konkrétní aplikaci, ne heslo k Apple účtu.
       *[other] { $name } tu vyžaduje heslo aplikace, ne vlastní heslo účtu.
    }
errors-auth-failed = Server nepřijal uživatelské jméno nebo heslo.
errors-needs-full-access = Trvalé mazání vyžaduje od Googlu ještě jedno oprávnění.
errors-needs-consent = Přihlas se znovu k Microsoftu, aby se zobrazila fotka účtu.
errors-alias-not-an-address = To není e-mailová adresa.
errors-alias-own-address = To je vlastní adresa účtu.
errors-alias-already-there = Tato adresa už tu je.
# A background request stopped because what started it was paused.
errors-held = požadavek na pozadí ustoupil
