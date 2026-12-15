jmap-submission-status = 배달 상태
jmap-submission-state = { $state ->
    [pending] 지정된 시간까지 메일 서버에서 보류 중입니다. 아직 취소할 수 있습니다.
    [final] 메일 서버에서 전송 처리되었습니다.
    [canceled] 메일 서버에서 취소되었습니다.
    [unavailable] 메일 서버에서 더 이상 상태를 보고하지 않습니다. 여기서 다시 보내지 않습니다. 보낸 편지함을 확인하십시오.
    [notSubmitted] 메일 서버에서 접수하지 않았습니다. 전송되지 않았습니다.
   *[other] 메일 서버의 응답을 기다리는 중입니다. 그동안 여기서 다시 보내지 않습니다.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] 배달됨
    [no] 거부됨
    [queued] 대기 중
   *[other] 배달 보고 없음
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = 이 기기에서 전송이 예약되었습니다. 전송하려면 Nimbra를 열어 두십시오.
jmap-submission-uncertain = 이 기기에서 전송을 시도했으며 이미 전송되었을 수 있습니다. 다시 시도하지 않습니다. 보낸 편지함을 확인한 후 예약을 취소하십시오.
jmap-submission-error = { $error }
jmap-submission-scheduled = 메일 서버에서 { $when }에 전송하도록 예약되었습니다. Nimbra가 닫혀 있어도 전송됩니다.
jmap-submission-device = 메일 서버에서 지금 “{ $subject }”을(를) 접수하지 못했으므로({ $error }) 지정된 시간에 이 기기에서 전송합니다. Nimbra를 열어 두십시오.
jmap-submission-refused = “{ $subject }”의 전송이 예약되지 않았습니다: { $error } 임시 보관함에 있습니다.
jmap-submission-unknown = “{ $subject }”에 대한 메일 서버의 응답이 도착하지 않았습니다. 서버에서 처리 결과를 알릴 때까지 여기서 다시 보내지 않습니다.
jmap-submission-undelivered = “{ $subject }”을(를) 전송했지만 다음 수신자가 거부했습니다: { $recipients }
jmap-submission-kept = “{ $subject }”을(를) 전송하지 않았습니다. 메일 서버에서 예약이 취소되었습니다. 임시 보관함에 있습니다.
jmap-submission-unavailable = 메일 서버에서 더 이상 “{ $subject }”의 상태를 보고하지 않습니다. 다시 보내지 않습니다. 보낸 편지함을 확인하십시오.
jmap-submission-edit-held = 이 메시지는 메일 서버에서 전송이 예약되었습니다. 편집하려면 예약을 취소하거나 시간 변경을 사용하십시오.
jmap-submission-may-have-sent = “{ $subject }”이(가) 이미 전송되었을 수 있습니다. 보낸 편지함을 확인한 후 예약을 취소하십시오.
