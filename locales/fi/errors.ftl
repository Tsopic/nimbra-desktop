# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Olet offline-tilassa. Nimbra jatkaa, kun yhteys palaa.
errors-signed-out = Kirjautumisesi on vanhentunut
errors-rate-limited = Gmail on juuri nyt kiireinen (liian monta pyyntöä). Yritä uudelleen hetken päästä.
errors-busy = Sähköpostipalvelin on kiireinen. Yritä hetken päästä uudelleen.
errors-may-have-arrived = Gmailin vastaus ei tullut perille. Tarkista yhteys.
errors-draft-gone = Luonnosta ei ole enää Gmailissa.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud vaatii tässä sovelluskohtaisen salasanan, ei Apple-tilisi salasanaa.
       *[other] Palvelu { $name } vaatii tässä sovellussalasanan, ei tilin omaa salasanaa.
    }
errors-auth-failed = Palvelin ei hyväksynyt käyttäjänimeä tai salasanaa.
errors-needs-full-access = Pysyvä poistaminen vaatii Googlelta vielä yhden luvan.
errors-needs-consent = Kirjaudu Microsoftiin uudelleen, jotta tilin kuva voidaan näyttää.
errors-alias-not-an-address = Se ei ole sähköpostiosoite.
errors-alias-own-address = Se on tilin oma osoite.
errors-alias-already-there = Osoite on jo listalla.
# A background request stopped because what started it was paused.
errors-held = taustapyyntö väistyi
