jmap-submission-status = Estado da entrega
jmap-submission-state = { $state ->
    [pending] Retida no servidor de correio até à hora agendada. Ainda pode ser cancelada.
    [final] Libertada pelo servidor de correio.
    [canceled] Cancelada no servidor de correio.
    [unavailable] O servidor de correio já não fornece informações sobre ela. Nunca será reenviada daqui: verifique Enviados.
    [notSubmitted] O servidor de correio nunca a aceitou. Não foi enviada.
   *[other] A aguardar a resposta do servidor de correio. Entretanto, não será reenviada daqui.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] entregue
    [no] recusada
    [queued] em fila
   *[other] entrega não comunicada
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Agendada neste dispositivo. Mantenha o Nimbra aberto para a enviar.
jmap-submission-uncertain = Foi tentado o envio a partir deste dispositivo e a mensagem pode ter sido enviada. Não haverá outra tentativa: verifique Enviados e cancele o agendamento.
jmap-submission-error = { $error }
jmap-submission-scheduled = Agendada para { $when } no servidor de correio. Será enviada mesmo com o Nimbra fechado.
jmap-submission-device = O servidor de correio não pôde aceitar “{ $subject }” agora ({ $error }), pelo que será enviada a partir deste dispositivo à hora agendada. Mantenha o Nimbra aberto.
jmap-submission-refused = “{ $subject }” não foi agendada: { $error } Está em Rascunhos.
jmap-submission-unknown = A resposta do servidor de correio para “{ $subject }” não chegou. Não será reenviada daqui até que o servidor informe o que aconteceu.
jmap-submission-undelivered = “{ $subject }” foi enviada, mas estes destinatários recusaram-na: { $recipients }
jmap-submission-kept = “{ $subject }” não foi enviada: o agendamento foi cancelado no servidor de correio. Está em Rascunhos.
jmap-submission-unavailable = O servidor de correio já não fornece informações sobre “{ $subject }”. Não será reenviada: verifique Enviados.
jmap-submission-edit-held = Esta mensagem está agendada no servidor de correio. Cancele o agendamento para a editar ou use Alterar hora.
jmap-submission-may-have-sent = “{ $subject }” pode já ter sido enviada. Verifique Enviados e cancele o agendamento.
