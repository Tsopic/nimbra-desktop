# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTI
search-tips = SUGGERIMENTI DI RICERCA
search-people = PERSONE
search-conversations = CONVERSAZIONI

# Empties the list of recent searches.
search-clear-recent = Cancella tutto
search-forget-recent = Rimuovi dalle recenti

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Da qualcuno
search-tip-cc = In copia a qualcuno
search-tip-bcc = Inviati a qualcuno in copia nascosta
search-tip-attachment = Con allegati
search-tip-unread = Solo da leggere
search-tip-week = Dell’ultima settimana

# The first row once something is typed. { $query } is what was typed.
search-all-results = Tutti i risultati per «{ $query }»
# Tooltip on a person found.
search-person-tip = Tutta la posta scambiata con questa persona

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Vedi l’unico risultato per «{ $query }»
search-see-count =
    { $n ->
        [one] Vedi { $count } risultato per «{ $query }»
       *[other] Vedi tutti i { $count } risultati per «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Vedi circa { $count } risultato per «{ $query }»
       *[other] Vedi tutti i circa { $count } risultati per «{ $query }»
    }
search-see-all = Vedi tutti i risultati per «{ $query }»

search-nothing-yet = Ancora niente qui. Premi Invio per cercare in tutto Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tutti gli account
search-searching = Ricerca in Gmail
search-clear = Cancella

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviga
search-hint-open = Apri
search-hint-account = Account
search-hint-close = Chiudi
search-trash-and-spam = Cestino e spam
search-trash-and-spam-tip = Cerca anche nel cestino e nello spam
