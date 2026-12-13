# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTES
search-tips = DICAS DE BUSCA
search-people = PESSOAS
search-conversations = CONVERSAS

# Empties the list of recent searches.
search-clear-recent = Limpar tudo
search-forget-recent = Remover dos recentes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De alguém
search-tip-cc = Com cópia para alguém
search-tip-bcc = Enviado a alguém em cópia oculta
search-tip-attachment = Com anexos
search-tip-unread = Só não lidas
search-tip-week = Da última semana

# The first row once something is typed. { $query } is what was typed.
search-all-results = Todos os resultados para “{ $query }”
# Tooltip on a person found.
search-person-tip = Todos os e-mails trocados com essa pessoa

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Ver o resultado para “{ $query }”
search-see-count =
    { $n ->
        [one] Ver { $count } resultado para “{ $query }”
       *[other] Ver todos os { $count } resultados para “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Ver cerca de { $count } resultado para “{ $query }”
       *[other] Ver todos os cerca de { $count } resultados para “{ $query }”
    }
search-see-all = Ver todos os resultados para “{ $query }”

search-nothing-yet = Nada aqui ainda. Pressione Return para buscar em todo o Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Todas as contas
search-searching = Buscando no Gmail
search-clear = Limpar

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navegar
search-hint-open = Abrir
search-hint-account = Conta
search-hint-close = Fechar
search-trash-and-spam = Lixeira e spam
search-trash-and-spam-tip = Buscar também na lixeira e no spam
