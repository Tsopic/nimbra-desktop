# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Είστε εκτός σύνδεσης. Το Nimbra θα ενημερωθεί μόλις επανέλθει η σύνδεση.
errors-signed-out = Η σύνδεσή σας έληξε
errors-rate-limited = Το Gmail είναι απασχολημένο αυτή τη στιγμή (πάρα πολλά αιτήματα). Δοκιμάστε ξανά σε ένα λεπτό.
errors-busy = Ο διακομιστής αλληλογραφίας είναι απασχολημένος. Δοκιμάστε ξανά σε λίγο.
errors-may-have-arrived = Η απάντηση του Gmail δεν έφτασε. Ελέγξτε τη σύνδεσή σας.
errors-draft-gone = Αυτό το πρόχειρο δεν υπάρχει πια στο Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Το iCloud χρειάζεται εδώ συνθηματικό για συγκεκριμένη εφαρμογή, όχι το συνθηματικό του Λογαριασμού Apple σας.
       *[other] Το { $name } χρειάζεται εδώ συνθηματικό εφαρμογής, όχι το συνθηματικό του ίδιου του λογαριασμού.
    }
errors-auth-failed = Ο διακομιστής δεν δέχτηκε το όνομα χρήστη ή το συνθηματικό.
errors-needs-full-access = Η οριστική διαγραφή χρειάζεται μία ακόμη άδεια από την Google.
errors-needs-consent = Συνδεθείτε ξανά στη Microsoft για να εμφανιστεί η φωτογραφία του λογαριασμού.
errors-alias-not-an-address = Αυτή δεν είναι διεύθυνση email.
errors-alias-own-address = Αυτή είναι η διεύθυνση του ίδιου του λογαριασμού.
errors-alias-already-there = Αυτή η διεύθυνση υπάρχει ήδη.
# A background request stopped because what started it was paused.
errors-held = ένα αίτημα στο παρασκήνιο υποχώρησε
