jmap-submission-status = Status de entrega
jmap-submission-state = { $state ->
    [pending] Retida no servidor de correio até o horário programado. Ainda pode ser cancelada.
    [final] Liberada pelo servidor de correio.
    [canceled] Cancelada no servidor de correio.
    [unavailable] O servidor de correio não informa mais sobre ela. Ela nunca será reenviada daqui: verifique Enviados.
    [notSubmitted] O servidor de correio nunca a aceitou. Ela não foi enviada.
   *[other] Aguardando a resposta do servidor de correio. Enquanto isso, ela não será reenviada daqui.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] entregue
    [no] recusada
    [queued] na fila
   *[other] entrega não informada
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Programada neste dispositivo. Mantenha o Nimbra aberto para enviá-la.
jmap-submission-uncertain = Houve uma tentativa de envio deste dispositivo e a mensagem pode ter sido enviada. Não haverá outra tentativa: verifique Enviados e cancele a programação.
jmap-submission-error = { $error }
jmap-submission-scheduled = Programada para { $when } no servidor de correio. Será enviada mesmo com o Nimbra fechado.
jmap-submission-device = O servidor de correio não pôde aceitar “{ $subject }” agora ({ $error }), então ela será enviada deste dispositivo no horário programado. Mantenha o Nimbra aberto.
jmap-submission-refused = “{ $subject }” não foi programada: { $error } Está em Rascunhos.
jmap-submission-unknown = A resposta do servidor de correio para “{ $subject }” não chegou. Ela não será reenviada daqui até que o servidor informe o que aconteceu.
jmap-submission-undelivered = “{ $subject }” foi enviada, mas estes destinatários a recusaram: { $recipients }
jmap-submission-kept = “{ $subject }” não foi enviada: sua programação foi cancelada no servidor de correio. Está em Rascunhos.
jmap-submission-unavailable = O servidor de correio não informa mais sobre “{ $subject }”. Ela não será reenviada: verifique Enviados.
jmap-submission-edit-held = Esta mensagem está programada no servidor de correio. Cancele a programação para editá-la ou use Mudar horário.
jmap-submission-may-have-sent = “{ $subject }” pode já ter sido enviada. Verifique Enviados e cancele a programação.
