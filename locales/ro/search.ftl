# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTE
search-tips = SFATURI DE CĂUTARE
search-people = PERSOANE
search-conversations = CONVERSAȚII

# Empties the list of recent searches.
search-clear-recent = Șterge tot
search-forget-recent = Elimină din recente

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De la cineva
search-tip-cc = Trimise cuiva în Cc
search-tip-bcc = Trimise cuiva în Bcc
search-tip-attachment = Cu atașamente
search-tip-unread = Doar necitite
search-tip-week = Din ultima săptămână

# The first row once something is typed. { $query } is what was typed.
search-all-results = Toate rezultatele pentru „{ $query }”
# Tooltip on a person found.
search-person-tip = Toate e-mailurile schimbate cu această persoană

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Vedeți rezultatul pentru „{ $query }”
search-see-count =
    { $n ->
        [one] Vedeți { $count } rezultat pentru „{ $query }”
        [few] Vedeți toate cele { $count } rezultate pentru „{ $query }”
       *[other] Vedeți toate cele { $count } de rezultate pentru „{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Vedeți cele aproximativ { $count } rezultat pentru „{ $query }”
        [few] Vedeți cele aproximativ { $count } rezultate pentru „{ $query }”
       *[other] Vedeți cele aproximativ { $count } de rezultate pentru „{ $query }”
    }
search-see-all = Vedeți toate rezultatele pentru „{ $query }”

search-nothing-yet = Încă nimic aici. Apăsați Enter pentru a căuta în tot Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Toate conturile
search-searching = Se caută în Gmail
search-clear = Șterge

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigare
search-hint-open = Deschide
search-hint-account = Cont
search-hint-close = Închide
search-trash-and-spam = Coș și spam
search-trash-and-spam-tip = Caută și în coș și în spam
