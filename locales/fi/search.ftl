# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = VIIMEISIMMÄT
search-tips = HAKUVINKIT
search-people = HENKILÖT
search-conversations = KESKUSTELUT

# Empties the list of recent searches.
search-clear-recent = Tyhjennä kaikki
search-forget-recent = Poista viimeisimmistä

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Lähettäjältä
search-tip-cc = Kopio henkilölle
search-tip-bcc = Piilokopio henkilölle
search-tip-attachment = Liitteelliset
search-tip-unread = Vain lukemattomat
search-tip-week = Viimeiseltä viikolta

# The first row once something is typed. { $query } is what was typed.
search-all-results = Kaikki tulokset haulle ”{ $query }”
# Tooltip on a person found.
search-person-tip = Kaikki viestit, joita olet vaihtanut hänen kanssaan

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Näytä 1 tulos haulle ”{ $query }”
search-see-count =
    { $n ->
        [one] Näytä { $count } tulos haulle ”{ $query }”
       *[other] Näytä kaikki { $count } tulosta haulle ”{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Näytä noin { $count } tulos haulle ”{ $query }”
       *[other] Näytä kaikki noin { $count } tulosta haulle ”{ $query }”
    }
search-see-all = Näytä kaikki tulokset haulle ”{ $query }”

search-nothing-yet = Täällä ei ole vielä mitään. Hae koko Gmailista painamalla rivinvaihtoa.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Kaikki tilit
search-searching = Haetaan Gmailista
search-clear = Tyhjennä

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Liiku
search-hint-open = Avaa
search-hint-account = Tili
search-hint-close = Sulje
search-trash-and-spam = Roskakori ja roskaposti
search-trash-and-spam-tip = Hae myös roskakorista ja roskapostista
