# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Ви офлайн. Nimbra наздожене, щойно з’єднання відновиться.
errors-signed-out = Термін дії входу минув
errors-rate-limited = Gmail зараз зайнятий (забагато запитів). Спробуйте ще раз за хвилину.
errors-busy = Поштовий сервер зараз зайнятий. Спробуйте ще раз трохи згодом.
errors-may-have-arrived = Відповідь від Gmail не надійшла. Перевірте з’єднання.
errors-draft-gone = Цієї чернетки вже немає в Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Тут iCloud потребує пароля для програми, а не пароля вашого облікового запису Apple.
       *[other] Тут { $name } потребує пароля застосунку, а не власного пароля облікового запису.
    }
errors-auth-failed = Сервер не прийняв ім’я користувача або пароль.
errors-needs-full-access = Для остаточного видалення потрібен ще один дозвіл від Google.
errors-needs-consent = Увійдіть у Microsoft ще раз, щоб показати фото облікового запису.
errors-alias-not-an-address = Це не адреса електронної пошти.
errors-alias-own-address = Це власна адреса облікового запису.
errors-alias-already-there = Ця адреса вже є.
# A background request stopped because what started it was paused.
errors-held = фоновий запит поступився місцем
