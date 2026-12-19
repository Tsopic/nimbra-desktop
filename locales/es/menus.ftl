# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Acerca de Nimbra
menu-app-check-for-updates = Buscar actualizaciones…
menu-app-settings = Ajustes…
menu-app-hide-nimbra = Ocultar Nimbra
menu-app-hide-others = Ocultar otros
menu-app-show-all = Mostrar todo
menu-app-quit-nimbra = Salir de Nimbra

menu-file = Archivo
menu-file-new-message = Nuevo mensaje
menu-file-check-for-mail = Comprobar correo
menu-file-print-conversation = Imprimir conversación…
menu-file-print-this-message = Imprimir este mensaje…
menu-file-close-window = Cerrar ventana

menu-edit = Edición
menu-edit-cut = Cortar
menu-edit-copy = Copiar
menu-edit-paste = Pegar
menu-edit-select-all = Seleccionar todo
menu-edit-find-mail = Buscar correo
menu-edit-command-palette = Paleta de comandos…

menu-view = Visualización
menu-view-show-or-hide-sidebar = Mostrar u ocultar barra lateral
menu-view-show-or-hide-list = Mostrar u ocultar lista
menu-view-original-formatting-or-reader = Formato original o vista de lectura
menu-view-default-text-size = Tamaño de texto predeterminado
menu-view-bigger-text = Texto más grande
menu-view-smaller-text = Texto más pequeño
menu-view-actual-size = Tamaño real
menu-view-zoom-in = Ampliar
menu-view-zoom-out = Reducir

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Apariencia
menu-appearance-system = Sistema
menu-appearance-light = Claro
menu-appearance-dark = Oscuro
menu-appearance-switch-light-and-dark = Alternar claro y oscuro

menu-message = Mensaje
menu-message-reply = Responder
menu-message-reply-all = Responder a todos
menu-message-forward = Reenviar
menu-message-forward-as-attachment = Reenviar como adjunto
menu-message-mark-done = Marcar como hecho
menu-message-mark-read-or-unread = Marcar como leído o no leído
menu-message-star = Destacar
menu-message-snooze = Posponer…
menu-message-move-to = Mover a…
menu-message-move-to-trash = Mover a la papelera
menu-message-report-spam = Marcar como spam
menu-message-undo = Deshacer

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Ventana
menu-window-minimize = Minimizar
menu-window-close-window = Cerrar ventana

menu-window-button-minimize = Minimizar
menu-window-button-maximize = Maximizar
menu-window-button-restore = Restaurar

menu-help = Ayuda
menu-help-report-a-problem = Informar de un problema…
menu-help-keyboard-shortcuts = Atajos de teclado
menu-help-release-notes = Notas de la versión
menu-help-diagnostics = Diagnóstico…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nuevo mensaje
menu-dock-inbox = Recibidos
menu-dock-starred = Destacados
menu-dock-snoozed = Pospuestos
menu-dock-drafts = Borradores
menu-dock-sent = Enviados

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Escribe un comando, un buzón o palabras para buscar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Carpeta o etiqueta
        [one] Carpeta o etiqueta
       *[other] Carpeta o etiqueta para { $n } conversaciones
    }
palette-move-to = Mover a…
palette-label = Etiquetar…
palette-hide-images = Ocultar imágenes en la vista de lectura
palette-show-images = Mostrar imágenes en la vista de lectura
palette-snooze = Posponer…
palette-all-inboxes = Todas las bandejas
# Beside an account's row, dimmed.
palette-account = Cuenta
# The last row while typing; $words is what was typed.
palette-search-mail = Buscar «{ $words }» en el correo
palette-inbox = Recibidos
palette-spam = Spam
palette-new-folder = Nueva carpeta…
palette-new-label = Nueva etiqueta…
# Group headings, shown in capitals.
palette-head-conversation = Esta conversación
palette-head-commands = Comandos
palette-head-go-to = Ir a
palette-head-mail = Correo
palette-head-recent = Recientes
palette-head-move-to = Mover a
palette-head-everywhere = En todas partes
# The badge before the field in Move to.
palette-move-to-badge = Mover a
palette-nowhere = Aún no hay adónde moverlo.
palette-no-matches = Sin resultados
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mover
palette-enter-open = Abrir
palette-enter-search = Buscar
palette-enter-run = Ejecutar
palette-hint-navigate = Navegar
palette-hint-commands = Comandos
palette-hint-close = Cerrar

menu-message-view-source = Ver código fuente (.eml)
palette-view-source = Ver mensaje sin formato (.eml)
palette-copy-source = Copiar mensaje sin formato (.eml)
