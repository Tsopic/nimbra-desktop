# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jeni jashtë linje. Nimbra do të përditësohet kur të kthehet lidhja.
errors-signed-out = Hyrja juaj ka skaduar
errors-rate-limited = Gmail është i zënë tani (shumë kërkesa). Provoni përsëri pas një minute.
errors-busy = Serveri i postës është i zënë. Provoni përsëri pas pak.
errors-may-have-arrived = Përgjigjja e Gmail nuk mbërriti. Kontrolloni lidhjen.
errors-draft-gone = Ajo skicë nuk është më në Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud kërkon këtu një fjalëkalim specifik për aplikacionin, jo fjalëkalimin e Llogarisë Apple.
       *[other] { $name } kërkon këtu një fjalëkalim aplikacioni, jo fjalëkalimin e vetë llogarisë.
    }
errors-auth-failed = Serveri nuk e pranoi emrin e përdoruesit ose fjalëkalimin.
errors-needs-full-access = Fshirja përgjithmonë kërkon edhe një leje nga Google.
errors-needs-consent = Hyni përsëri në Microsoft për të shfaqur foton e llogarisë.
errors-alias-not-an-address = Kjo nuk është adresë emaili.
errors-alias-own-address = Kjo është vetë adresa e llogarisë.
errors-alias-already-there = Kjo adresë është tashmë aty.
# A background request stopped because what started it was paused.
errors-held = një kërkesë në sfond u ndal
