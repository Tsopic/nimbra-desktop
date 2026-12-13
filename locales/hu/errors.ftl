# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Offline állapotban van. A Nimbra pótolja a lemaradást, amikor visszatér a kapcsolat.
errors-signed-out = A bejelentkezése lejárt
errors-rate-limited = A Gmail most túlterhelt (túl sok kérés). Próbálja újra egy perc múlva.
errors-busy = A levelezőszerver most túlterhelt. Próbálja újra egy pillanat múlva.
errors-may-have-arrived = A Gmail válasza nem érkezett meg. Ellenőrizze a kapcsolatot.
errors-draft-gone = Ez a piszkozat már nincs a Gmailben.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Az iCloudhoz itt alkalmazásspecifikus jelszó kell, nem az Apple-fiókja jelszava.
       *[other] Ehhez itt alkalmazásjelszó kell, nem a fiók saját jelszava: { $name }.
    }
errors-auth-failed = A szerver nem fogadta el a felhasználónevet vagy a jelszót.
errors-needs-full-access = A végleges törléshez még egy engedély kell a Google-tól.
errors-needs-consent = Jelentkezzen be újra a Microsofthoz a fiók fotójának megjelenítéséhez.
errors-alias-not-an-address = Ez nem e-mail-cím.
errors-alias-own-address = Ez a fiók saját címe.
errors-alias-already-there = Ez a cím már szerepel.
# A background request stopped because what started it was paused.
errors-held = egy háttérkérés átadta a helyét
