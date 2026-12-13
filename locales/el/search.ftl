# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = ΠΡΟΣΦΑΤΑ
search-tips = ΣΥΜΒΟΥΛΕΣ ΑΝΑΖΗΤΗΣΗΣ
search-people = ΑΤΟΜΑ
search-conversations = ΣΥΖΗΤΗΣΕΙΣ

# Empties the list of recent searches.
search-clear-recent = Απαλοιφή όλων
search-forget-recent = Αφαίρεση από τα πρόσφατα

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Από κάποιον
search-tip-cc = Σε κοινοποίηση προς κάποιον
search-tip-bcc = Σε κρυφή κοινοποίηση προς κάποιον
search-tip-attachment = Με συνημμένα
search-tip-unread = Μόνο μη αναγνωσμένα
search-tip-week = Από την τελευταία εβδομάδα

# The first row once something is typed. { $query } is what was typed.
search-all-results = Όλα τα αποτελέσματα για «{ $query }»
# Tooltip on a person found.
search-person-tip = Όλα τα μηνύματα που έχετε ανταλλάξει μαζί του

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Δείτε το 1 αποτέλεσμα για «{ $query }»
search-see-count =
    { $n ->
        [one] Δείτε { $count } αποτέλεσμα για «{ $query }»
       *[other] Δείτε και τα { $count } αποτελέσματα για «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Δείτε περίπου { $count } αποτέλεσμα για «{ $query }»
       *[other] Δείτε και τα περίπου { $count } αποτελέσματα για «{ $query }»
    }
search-see-all = Δείτε όλα τα αποτελέσματα για «{ $query }»

search-nothing-yet = Τίποτα εδώ ακόμη. Πατήστε Return για αναζήτηση σε όλο το Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Όλοι οι λογαριασμοί
search-searching = Αναζήτηση στο Gmail
search-clear = Απαλοιφή

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Πλοήγηση
search-hint-open = Άνοιγμα
search-hint-account = Λογαριασμός
search-hint-close = Κλείσιμο
search-trash-and-spam = Κάδος και ανεπιθύμητα
search-trash-and-spam-tip = Αναζήτηση και στον κάδο και στα ανεπιθύμητα
