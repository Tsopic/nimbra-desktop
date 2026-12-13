# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Çevrimdışısınız. Bağlantı geri geldiğinde Nimbra eksikleri tamamlayacak.
errors-signed-out = Oturumunuzun süresi doldu
errors-rate-limited = Gmail şu anda meşgul (çok fazla istek). Bir dakika sonra yeniden deneyin.
errors-busy = Posta sunucusu meşgul. Biraz sonra yeniden deneyin.
errors-may-have-arrived = Gmail’den yanıt gelmedi. Bağlantınızı kontrol edin.
errors-draft-gone = Bu taslak artık Gmail’de değil.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud burada Apple Hesabı parolanızı değil, uygulamaya özel bir parola istiyor.
       *[other] { $name } burada hesabın kendi parolasını değil, bir uygulama parolası istiyor.
    }
errors-auth-failed = Sunucu kullanıcı adını veya parolayı kabul etmedi.
errors-needs-full-access = Kalıcı olarak silmek için Google’dan bir izin daha gerekiyor.
errors-needs-consent = Hesabın fotoğrafını göstermek için Microsoft’ta yeniden oturum açın.
errors-alias-not-an-address = Bu bir e-posta adresi değil.
errors-alias-own-address = Bu, hesabın kendi adresi.
errors-alias-already-there = Bu adres zaten var.
# A background request stopped because what started it was paused.
errors-held = bir arka plan isteği geri çekildi
