# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SENESTE
search-tips = SØGETIPS
search-people = PERSONER
search-conversations = SAMTALER

# Empties the list of recent searches.
search-clear-recent = Ryd alle
search-forget-recent = Fjern fra seneste

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Fra en person
search-tip-cc = Kopi til en person
search-tip-bcc = Sendt til en person, skjult
search-tip-attachment = Med bilag
search-tip-unread = Kun ulæste
search-tip-week = Fra den seneste uge

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle resultater for “{ $query }”
# Tooltip on a person found.
search-person-tip = Al mail udvekslet med personen

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Se det ene resultat for “{ $query }”
search-see-count =
    { $n ->
        [one] Se alle { $count } resultat for “{ $query }”
       *[other] Se alle { $count } resultater for “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Se alle cirka { $count } resultat for “{ $query }”
       *[other] Se alle cirka { $count } resultater for “{ $query }”
    }
search-see-all = Se alle resultater for “{ $query }”

search-nothing-yet = Intet her endnu. Tryk på Retur for at søge i hele Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle konti
search-searching = Søger i Gmail
search-clear = Ryd

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviger
search-hint-open = Åbn
search-hint-account = Konto
search-hint-close = Luk
search-trash-and-spam = Papirkurv og spam
search-trash-and-spam-tip = Søg også i papirkurv og spam
