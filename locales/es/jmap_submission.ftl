jmap-submission-status = Estado de entrega
jmap-submission-state = { $state ->
    [pending] Retenido en el servidor de correo hasta la hora programada. Aún se puede cancelar.
    [final] Liberado por el servidor de correo.
    [canceled] Cancelado en el servidor de correo.
    [unavailable] El servidor de correo ya no informa sobre él. No se volverá a enviar desde aquí: comprueba Enviados.
    [notSubmitted] El servidor de correo nunca lo aceptó. No se envió.
   *[other] Esperando la respuesta del servidor de correo. Mientras tanto, no se volverá a enviar desde aquí.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] entregado
    [no] rechazado
    [queued] en cola
   *[other] sin información de entrega
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Programado en este dispositivo. Mantén Nimbra abierto para enviarlo.
jmap-submission-uncertain = Se intentó enviar desde este dispositivo y puede que se haya enviado. No se volverá a intentar: comprueba Enviados y después cancela la programación.
jmap-submission-error = { $error }
jmap-submission-scheduled = Programado para { $when } en el servidor de correo. Se enviará aunque Nimbra esté cerrado.
jmap-submission-device = El servidor de correo no pudo aceptar «{ $subject }» ahora ({ $error }), así que se enviará desde este dispositivo a la hora programada. Mantén Nimbra abierto.
jmap-submission-refused = «{ $subject }» no se programó: { $error } Está en Borradores.
jmap-submission-unknown = No llegó la respuesta del servidor de correo para «{ $subject }». No se volverá a enviar desde aquí hasta que el servidor informe de qué ocurrió.
jmap-submission-undelivered = «{ $subject }» se envió, pero estos destinatarios lo rechazaron: { $recipients }
jmap-submission-kept = «{ $subject }» no se envió: se canceló su programación en el servidor de correo. Está en Borradores.
jmap-submission-unavailable = El servidor de correo ya no informa sobre «{ $subject }». No se volverá a enviar: comprueba Enviados.
jmap-submission-edit-held = Este mensaje está programado en el servidor de correo. Cancela la programación para editarlo o usa Cambiar hora.
jmap-submission-may-have-sent = Es posible que «{ $subject }» ya se haya enviado. Comprueba Enviados y después cancela la programación.
