# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Você está off-line. O Nimbra vai se atualizar quando a conexão voltar.
errors-signed-out = Seu login expirou
errors-rate-limited = O Gmail está ocupado agora (solicitações demais). Tente de novo daqui a um minuto.
errors-busy = O servidor de e-mail está ocupado. Tente de novo daqui a pouco.
errors-may-have-arrived = A resposta do Gmail não chegou. Verifique sua conexão.
errors-draft-gone = Esse rascunho não está mais no Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Aqui o iCloud precisa de uma senha específica de app, não da senha da sua Conta Apple.
       *[other] Aqui o { $name } precisa de uma senha de app, não da senha da própria conta.
    }
errors-auth-failed = O servidor não aceitou o nome de usuário ou a senha.
errors-needs-full-access = Excluir permanentemente exige mais uma permissão do Google.
errors-needs-consent = Entre na Microsoft de novo para mostrar a foto da conta.
errors-alias-not-an-address = Isso não é um endereço de e-mail.
errors-alias-own-address = Esse é o próprio endereço da conta.
errors-alias-already-there = Esse endereço já está lá.
# A background request stopped because what started it was paused.
errors-held = uma solicitação em segundo plano foi interrompida
