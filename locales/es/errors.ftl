# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = No tienes conexión. Nimbra se pondrá al día cuando vuelva la conexión.
errors-signed-out = Tu inicio de sesión caducó
errors-rate-limited = Gmail está ocupado ahora mismo (demasiadas solicitudes). Vuelve a intentarlo en un minuto.
errors-busy = El servidor de correo está ocupado. Vuelve a intentarlo en un momento.
errors-may-have-arrived = No llegó la respuesta de Gmail. Revisa tu conexión.
errors-draft-gone = Ese borrador ya no está en Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Aquí iCloud necesita una contraseña específica de app, no la contraseña de tu Cuenta de Apple.
       *[other] Aquí { $name } necesita una contraseña de aplicación, no la contraseña de la cuenta.
    }
errors-auth-failed = El servidor no aceptó el nombre de usuario o la contraseña.
errors-needs-full-access = Eliminar definitivamente requiere un permiso más de Google.
errors-needs-consent = Vuelve a iniciar sesión en Microsoft para mostrar la foto de la cuenta.
errors-alias-not-an-address = Eso no es una dirección de correo.
errors-alias-own-address = Esa es la dirección de la propia cuenta.
errors-alias-already-there = Esa dirección ya está.
# A background request stopped because what started it was paused.
errors-held = una solicitud en segundo plano cedió el paso
