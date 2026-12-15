jmap-submission-status = Teslimat durumu
jmap-submission-state = { $state ->
    [pending] Zamanı gelene kadar posta sunucusunda bekletiliyor. Hâlâ iptal edilebilir.
    [final] Posta sunucusu tarafından gönderime bırakıldı.
    [canceled] Posta sunucusunda iptal edildi.
    [unavailable] Posta sunucusu artık durumunu bildirmiyor. Buradan bir daha gönderilmez: Gönderilenler’i kontrol edin.
    [notSubmitted] Posta sunucusu iletiyi hiç kabul etmedi. Gönderilmedi.
   *[other] Posta sunucusunun yanıtı bekleniyor. Bu sırada buradan yeniden gönderilmez.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] teslim edildi
    [no] reddedildi
    [queued] sıraya alındı
   *[other] teslimat bildirilmedi
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Bu cihazda planlandı. Göndermek için Nimbra’yı açık tutun.
jmap-submission-uncertain = Bu cihazdan gönderilmesi denendi ve gönderilmiş olabilir. Yeniden denenmez: Gönderilenler’i kontrol edin, sonra planı iptal edin.
jmap-submission-error = { $error }
jmap-submission-scheduled = Posta sunucusunda { $when } için planlandı. Nimbra kapalı olsa da gönderilir.
jmap-submission-device = Posta sunucusu “{ $subject }” iletisini şu anda kabul edemedi ({ $error }); bu yüzden zamanı geldiğinde bu cihazdan gönderilir. Nimbra’yı açık tutun.
jmap-submission-refused = “{ $subject }” planlanmadı: { $error } Taslaklarda.
jmap-submission-unknown = “{ $subject }” için posta sunucusunun yanıtı gelmedi. Sunucu iletinin durumunu bildirene kadar buradan yeniden gönderilmez.
jmap-submission-undelivered = “{ $subject }” gönderildi, ancak şu alıcılar reddetti: { $recipients }
jmap-submission-kept = “{ $subject }” gönderilmedi: planı posta sunucusunda iptal edildi. Taslaklarda.
jmap-submission-unavailable = Posta sunucusu artık “{ $subject }” iletisinin durumunu bildirmiyor. Yeniden gönderilmez: Gönderilenler’i kontrol edin.
jmap-submission-edit-held = Bu ileti posta sunucusunda planlandı. Düzenlemek için planı iptal edin veya Zamanı değiştir’i kullanın.
jmap-submission-may-have-sent = “{ $subject }” zaten gönderilmiş olabilir. Gönderilenler’i kontrol edin, sonra planı iptal edin.
