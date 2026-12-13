# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 오프라인 상태입니다. 연결되면 Nimbra가 이어서 동기화합니다.
errors-signed-out = 로그인이 만료되었습니다
errors-rate-limited = 지금은 Gmail이 혼잡합니다(요청이 너무 많음). 잠시 후 다시 시도하십시오.
errors-busy = 메일 서버가 혼잡합니다. 잠시 후 다시 시도하십시오.
errors-may-have-arrived = Gmail의 응답이 도착하지 않았습니다. 연결 상태를 확인하십시오.
errors-draft-gone = 해당 임시 저장 메일이 더 이상 Gmail에 없습니다.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] 여기에는 Apple 계정 암호가 아니라 앱 전용 암호가 필요합니다.
       *[other] { $name }에서는 여기에 계정 암호가 아니라 앱 암호가 필요합니다.
    }
errors-auth-failed = 서버가 사용자 이름 또는 암호를 받아들이지 않았습니다.
errors-needs-full-access = 영구적으로 삭제하려면 Google의 권한이 하나 더 필요합니다.
errors-needs-consent = 계정 사진을 표시하려면 Microsoft에 다시 로그인하십시오.
errors-alias-not-an-address = 이메일 주소가 아닙니다.
errors-alias-own-address = 이 계정의 주소입니다.
errors-alias-already-there = 이미 추가된 주소입니다.
# A background request stopped because what started it was paused.
errors-held = 백그라운드 요청이 중단됨
