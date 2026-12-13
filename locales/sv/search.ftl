# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SENASTE
search-tips = SÖKTIPS
search-people = PERSONER
search-conversations = KONVERSATIONER

# Empties the list of recent searches.
search-clear-recent = Rensa alla
search-forget-recent = Ta bort från senaste

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Från någon
search-tip-cc = Kopia till någon
search-tip-bcc = Dold kopia till någon
search-tip-attachment = Med bilagor
search-tip-unread = Bara olästa
search-tip-week = Från den senaste veckan

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alla resultat för ”{ $query }”
# Tooltip on a person found.
search-person-tip = All e-post som ni har skickat till varandra

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Visa det enda resultatet för ”{ $query }”
search-see-count =
    { $n ->
        [one] Visa { $count } resultat för ”{ $query }”
       *[other] Visa alla { $count } resultat för ”{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Visa cirka { $count } resultat för ”{ $query }”
       *[other] Visa alla cirka { $count } resultat för ”{ $query }”
    }
search-see-all = Visa alla resultat för ”{ $query }”

search-nothing-yet = Inget här än. Tryck på returtangenten för att söka i hela Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alla konton
search-searching = Söker i Gmail
search-clear = Rensa

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigera
search-hint-open = Öppna
search-hint-account = Konto
search-hint-close = Stäng
search-trash-and-spam = Papperskorg och skräppost
search-trash-and-spam-tip = Sök även i papperskorgen och skräpposten
