# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECIENTES
search-tips = CONSEJOS DE BÚSQUEDA
search-people = PERSONAS
search-conversations = CONVERSACIONES

# Empties the list of recent searches.
search-clear-recent = Borrar todo
search-forget-recent = Quitar de recientes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De alguien
search-tip-cc = Con copia a alguien
search-tip-bcc = Enviado a alguien con copia oculta
search-tip-attachment = Con adjuntos
search-tip-unread = Solo no leídos
search-tip-week = De la última semana

# The first row once something is typed. { $query } is what was typed.
search-all-results = Todos los resultados de «{ $query }»
# Tooltip on a person found.
search-person-tip = Todo el correo intercambiado con esta persona

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Ver el resultado de «{ $query }»
search-see-count =
    { $n ->
        [one] Ver { $count } resultado de «{ $query }»
       *[other] Ver los { $count } resultados de «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Ver aproximadamente { $count } resultado de «{ $query }»
       *[other] Ver los aproximadamente { $count } resultados de «{ $query }»
    }
search-see-all = Ver todos los resultados de «{ $query }»

search-nothing-yet = Aún no hay nada aquí. Pulsa Intro para buscar en todo Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Todas las cuentas
search-searching = Buscando en Gmail
search-clear = Borrar

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navegar
search-hint-open = Abrir
search-hint-account = Cuenta
search-hint-close = Cerrar
search-trash-and-spam = Papelera y spam
search-trash-and-spam-tip = Buscar también en la papelera y el spam
