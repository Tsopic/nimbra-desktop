# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENT
search-tips = ZOEKTIPS
search-people = PERSONEN
search-conversations = GESPREKKEN

# Empties the list of recent searches.
search-clear-recent = Wis alles
search-forget-recent = Verwijder uit recent

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Van iemand
search-tip-cc = Kopie aan iemand
search-tip-bcc = Onzichtbaar aan iemand
search-tip-attachment = Met bijlagen
search-tip-unread = Alleen ongelezen
search-tip-week = Van de afgelopen week

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle resultaten voor “{ $query }”
# Tooltip on a person found.
search-person-tip = Alle e-mail met deze persoon

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Bekijk het ene resultaat voor “{ $query }”
search-see-count =
    { $n ->
        [one] Bekijk { $count } resultaat voor “{ $query }”
       *[other] Bekijk alle { $count } resultaten voor “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Bekijk ongeveer { $count } resultaat voor “{ $query }”
       *[other] Bekijk alle circa { $count } resultaten voor “{ $query }”
    }
search-see-all = Bekijk alle resultaten voor “{ $query }”

search-nothing-yet = Nog niets hier. Druk op Return om in heel Gmail te zoeken.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle accounts
search-searching = Zoeken in Gmail
search-clear = Wis

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigeer
search-hint-open = Open
search-hint-account = Account
search-hint-close = Sluit
search-trash-and-spam = Prullenbak en spam
search-trash-and-spam-tip = Ook in prullenbak en spam zoeken
