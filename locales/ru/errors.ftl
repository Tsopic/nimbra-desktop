# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Нет подключения к сети. Nimbra наверстает, когда связь вернётся.
errors-signed-out = Срок входа истёк
errors-rate-limited = Gmail сейчас занят (слишком много запросов). Повторите через минуту.
errors-busy = Почтовый сервер сейчас занят. Повторите чуть позже.
errors-may-have-arrived = Ответ от Gmail не пришёл. Проверьте подключение.
errors-draft-gone = Этого черновика больше нет в Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Для iCloud здесь нужен пароль для приложения, а не пароль от аккаунта Apple.
       *[other] Для { $name } здесь нужен пароль приложения, а не пароль самого аккаунта.
    }
errors-auth-failed = Сервер не принял имя пользователя или пароль.
errors-needs-full-access = Для удаления навсегда нужно ещё одно разрешение от Google.
errors-needs-consent = Войдите в Microsoft ещё раз, чтобы показать фото аккаунта.
errors-alias-not-an-address = Это не адрес электронной почты.
errors-alias-own-address = Это собственный адрес аккаунта.
errors-alias-already-there = Этот адрес уже добавлен.
# A background request stopped because what started it was paused.
errors-held = фоновый запрос уступил очередь
