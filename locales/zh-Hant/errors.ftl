# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 你目前離線。連線恢復後，Nimbra 會自動同步。
errors-signed-out = 你的登入已過期
errors-rate-limited = Gmail 目前忙碌中（請求過多）。請過一分鐘再試一次。
errors-busy = 郵件伺服器忙碌中。請稍後再試一次。
errors-may-have-arrived = 沒有收到 Gmail 的回應。請檢查你的連線。
errors-draft-gone = 該草稿已不在 Gmail 中。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud 在此需要 App 專用密碼，而不是你的 Apple 帳號密碼。
       *[other] { $name } 在此需要應用程式密碼，而不是帳號本身的密碼。
    }
errors-auth-failed = 伺服器不接受此使用者名稱或密碼。
errors-needs-full-access = 永久刪除需要 Google 再授予一項權限。
errors-needs-consent = 請再次登入 Microsoft 以顯示帳號的照片。
errors-alias-not-an-address = 這不是電子郵件地址。
errors-alias-own-address = 這是帳號本身的地址。
errors-alias-already-there = 此地址已存在。
# A background request stopped because what started it was paused.
errors-held = 背景請求已讓出
