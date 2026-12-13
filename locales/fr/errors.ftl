# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Vous êtes hors ligne. Nimbra se mettra à jour au retour de la connexion.
errors-signed-out = Votre connexion a expiré
errors-rate-limited = Gmail est occupé pour le moment (trop de requêtes). Réessayez dans une minute.
errors-busy = Le serveur de messagerie est occupé. Réessayez dans un instant.
errors-may-have-arrived = La réponse de Gmail n’est pas arrivée. Vérifiez votre connexion.
errors-draft-gone = Ce brouillon n’est plus dans Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud nécessite ici un mot de passe pour app, pas le mot de passe de votre compte Apple.
       *[other] { $name } nécessite ici un mot de passe d’application, pas le mot de passe du compte.
    }
errors-auth-failed = Le serveur n’a pas accepté le nom d’utilisateur ou le mot de passe.
errors-needs-full-access = La suppression définitive nécessite une autorisation de plus de Google.
errors-needs-consent = Reconnectez-vous à Microsoft pour afficher la photo du compte.
errors-alias-not-an-address = Ce n’est pas une adresse e-mail.
errors-alias-own-address = C’est l’adresse du compte lui-même.
errors-alias-already-there = Cette adresse est déjà présente.
# A background request stopped because what started it was paused.
errors-held = une requête en arrière-plan a cédé la place
