# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Πληροφορίες για το Nimbra
menu-app-check-for-updates = Έλεγχος για ενημερώσεις…
menu-app-settings = Ρυθμίσεις…
menu-app-hide-nimbra = Απόκρυψη του Nimbra
menu-app-hide-others = Απόκρυψη άλλων
menu-app-show-all = Εμφάνιση όλων
menu-app-quit-nimbra = Έξοδος από το Nimbra

menu-file = Αρχείο
menu-file-new-message = Νέο μήνυμα
menu-file-check-for-mail = Έλεγχος για νέα μηνύματα
menu-file-print-conversation = Εκτύπωση συζήτησης…
menu-file-print-this-message = Εκτύπωση αυτού του μηνύματος…
menu-file-close-window = Κλείσιμο παραθύρου

menu-edit = Επεξεργασία
menu-edit-cut = Αποκοπή
menu-edit-copy = Αντιγραφή
menu-edit-paste = Επικόλληση
menu-edit-select-all = Επιλογή όλων
menu-edit-find-mail = Αναζήτηση μηνυμάτων
menu-edit-command-palette = Παλέτα εντολών…

menu-view = Προβολή
menu-view-show-or-hide-sidebar = Εμφάνιση ή απόκρυψη πλαϊνής στήλης
menu-view-show-or-hide-list = Εμφάνιση ή απόκρυψη λίστας
menu-view-original-formatting-or-reader = Αρχική μορφοποίηση ή προβολή ανάγνωσης
menu-view-default-text-size = Προεπιλεγμένο μέγεθος κειμένου
menu-view-bigger-text = Μεγαλύτερο κείμενο
menu-view-smaller-text = Μικρότερο κείμενο
menu-view-actual-size = Πραγματικό μέγεθος
menu-view-zoom-in = Μεγέθυνση
menu-view-zoom-out = Σμίκρυνση

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Εμφάνιση
menu-appearance-system = Σύστημα
menu-appearance-light = Ανοιχτόχρωμο
menu-appearance-dark = Σκουρόχρωμο
menu-appearance-switch-light-and-dark = Εναλλαγή ανοιχτόχρωμου και σκουρόχρωμου

menu-message = Μήνυμα
menu-message-reply = Απάντηση
menu-message-reply-all = Απάντηση σε όλους
menu-message-forward = Προώθηση
menu-message-forward-as-attachment = Προώθηση ως συνημμένο
menu-message-mark-done = Ολοκλήρωση
menu-message-mark-read-or-unread = Σήμανση ως αναγνωσμένου ή μη
menu-message-star = Αστέρι
menu-message-snooze = Αναβολή…
menu-message-move-to = Μετακίνηση σε…
menu-message-move-to-trash = Μετακίνηση στον Κάδο
menu-message-report-spam = Αναφορά ως ανεπιθύμητου
menu-message-undo = Αναίρεση

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Παράθυρο
menu-window-minimize = Ελαχιστοποίηση
menu-window-close-window = Κλείσιμο παραθύρου

menu-window-button-minimize = Ελαχιστοποίηση
menu-window-button-maximize = Μεγιστοποίηση
menu-window-button-restore = Επαναφορά

menu-help = Βοήθεια
menu-help-report-a-problem = Αναφορά προβλήματος…
menu-help-keyboard-shortcuts = Συντομεύσεις πληκτρολογίου
menu-help-release-notes = Σημειώσεις έκδοσης
menu-help-diagnostics = Διαγνωστικά…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Νέο μήνυμα
menu-dock-inbox = Εισερχόμενα
menu-dock-starred = Με αστέρι
menu-dock-snoozed = Σε αναβολή
menu-dock-drafts = Πρόχειρα
menu-dock-sent = Απεσταλμένα

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Πληκτρολογήστε εντολή, γραμματοκιβώτιο ή λέξεις για αναζήτηση
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Φάκελος ή ετικέτα
        [one] Φάκελος ή ετικέτα
       *[other] Φάκελος ή ετικέτα για { $n } συζητήσεις
    }
palette-move-to = Μετακίνηση σε…
palette-label = Ετικέτα…
palette-hide-images = Απόκρυψη εικόνων στην προβολή ανάγνωσης
palette-show-images = Εμφάνιση εικόνων στην προβολή ανάγνωσης
palette-snooze = Αναβολή…
palette-all-inboxes = Όλα τα εισερχόμενα
# Beside an account's row, dimmed.
palette-account = Λογαριασμός
# The last row while typing; $words is what was typed.
palette-search-mail = Αναζήτηση μηνυμάτων για «{ $words }»
palette-inbox = Εισερχόμενα
palette-spam = Ανεπιθύμητα
palette-new-folder = Νέος φάκελος…
palette-new-label = Νέα ετικέτα…
# Group headings, shown in capitals.
palette-head-conversation = Αυτή η συζήτηση
palette-head-commands = Εντολές
palette-head-go-to = Μετάβαση
palette-head-mail = Μηνύματα
palette-head-recent = Πρόσφατα
palette-head-move-to = Μετακίνηση σε
palette-head-everywhere = Παντού
# The badge before the field in Move to.
palette-move-to-badge = Μετακίνηση σε
palette-nowhere = Δεν υπάρχει ακόμη πού να μετακινηθεί.
palette-no-matches = Κανένα αποτέλεσμα
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Μετακίνηση
palette-enter-open = Άνοιγμα
palette-enter-search = Αναζήτηση
palette-enter-run = Εκτέλεση
palette-hint-navigate = Πλοήγηση
palette-hint-commands = Εντολές
palette-hint-close = Κλείσιμο

menu-message-view-source = Προβολή πηγαίου κώδικα (.eml)
palette-view-source = Προβολή ακατέργαστου μηνύματος (.eml)
palette-copy-source = Αντιγραφή ακατέργαστου μηνύματος (.eml)
