# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = オフラインです。接続が戻るとNimbraが同期します。
errors-signed-out = サインインの有効期限が切れました
errors-rate-limited = Gmailが混み合っています（リクエストが多すぎます）。1分後にもう一度お試しください。
errors-busy = メールサーバーが混み合っています。しばらくしてからもう一度お試しください。
errors-may-have-arrived = Gmailからの応答が届きませんでした。接続を確認してください。
errors-draft-gone = その下書きはGmailにもうありません。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloudでは、Apple Accountのパスワードではなく、App用パスワードが必要です。
       *[other] { $name }では、アカウント自体のパスワードではなく、アプリパスワードが必要です。
    }
errors-auth-failed = サーバーがユーザ名またはパスワードを受け付けませんでした。
errors-needs-full-access = 完全に削除するには、Googleの追加の許可が必要です。
errors-needs-consent = アカウントの写真を表示するには、Microsoftにもう一度サインインしてください。
errors-alias-not-an-address = メールアドレスではありません。
errors-alias-own-address = それはアカウント自体のアドレスです。
errors-alias-already-there = そのアドレスはすでにあります。
# A background request stopped because what started it was paused.
errors-held = バックグラウンドのリクエストが中断されました
