# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 你已离线。连接恢复后，Nimbra 会自动同步。
errors-signed-out = 你的登录已过期
errors-rate-limited = Gmail 目前繁忙（请求过多）。请过一分钟再试。
errors-busy = 邮件服务器繁忙。请稍后再试。
errors-may-have-arrived = 未收到 Gmail 的回应。请检查你的网络连接。
errors-draft-gone = 该草稿已不在 Gmail 中。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] 此处 iCloud 需要 App 专用密码，而不是你的 Apple 账户密码。
       *[other] 此处 { $name } 需要 App 密码，而不是账户本身的密码。
    }
errors-auth-failed = 服务器不接受此用户名或密码。
errors-needs-full-access = 永久删除还需要 Google 授予一项权限。
errors-needs-consent = 请重新登录 Microsoft 以显示账户的照片。
errors-alias-not-an-address = 这不是一个电子邮件地址。
errors-alias-own-address = 这是账户本身的地址。
errors-alias-already-there = 该地址已存在。
# A background request stopped because what started it was paused.
errors-held = 后台请求已让步
