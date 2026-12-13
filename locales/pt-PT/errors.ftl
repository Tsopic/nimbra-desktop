# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sem ligação. O Nimbra atualiza tudo quando a ligação voltar.
errors-signed-out = A sessão expirou
errors-rate-limited = O Gmail está ocupado (demasiados pedidos). Tente novamente dentro de um minuto.
errors-busy = O servidor de correio está ocupado. Tente novamente dentro de momentos.
errors-may-have-arrived = A resposta do Gmail não chegou. Verifique a ligação.
errors-draft-gone = Esse rascunho já não está no Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] O iCloud precisa aqui de uma palavra-passe específica da app, não da palavra-passe da Conta Apple.
       *[other] { $name } precisa aqui de uma palavra-passe de app, não da palavra-passe da conta.
    }
errors-auth-failed = O servidor não aceitou o nome de utilizador ou a palavra-passe.
errors-needs-full-access = Eliminar permanentemente precisa de mais uma permissão da Google.
errors-needs-consent = Inicie sessão na Microsoft novamente para mostrar a fotografia da conta.
errors-alias-not-an-address = Isso não é um endereço de e-mail.
errors-alias-own-address = Esse é o endereço da própria conta.
errors-alias-already-there = Esse endereço já existe.
# A background request stopped because what started it was paused.
errors-held = um pedido em segundo plano foi interrompido
