# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RÉCENTES
search-tips = ASTUCES DE RECHERCHE
search-people = PERSONNES
search-conversations = CONVERSATIONS

# Empties the list of recent searches.
search-clear-recent = Tout effacer
search-forget-recent = Retirer des récentes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = D’une personne
search-tip-cc = Une personne en copie
search-tip-bcc = Une personne en copie cachée
search-tip-attachment = Avec pièces jointes
search-tip-unread = Non lus seulement
search-tip-week = De la semaine passée

# The first row once something is typed. { $query } is what was typed.
search-all-results = Tous les résultats pour « { $query } »
# Tooltip on a person found.
search-person-tip = Tous les messages échangés avec cette personne

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Voir le résultat pour « { $query } »
search-see-count =
    { $n ->
        [one] Voir { $count } résultat pour « { $query } »
       *[other] Voir les { $count } résultats pour « { $query } »
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Voir environ { $count } résultat pour « { $query } »
       *[other] Voir les quelque { $count } résultats pour « { $query } »
    }
search-see-all = Voir tous les résultats pour « { $query } »

search-nothing-yet = Rien pour l’instant. Appuyez sur Entrée pour chercher dans tout Gmail.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tous les comptes
search-searching = Recherche dans Gmail
search-clear = Effacer

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviguer
search-hint-open = Ouvrir
search-hint-account = Compte
search-hint-close = Fermer
search-trash-and-spam = Corbeille et spam
search-trash-and-spam-tip = Chercher aussi dans la corbeille et les spams
