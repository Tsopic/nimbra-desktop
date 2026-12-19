# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Valittu kaikki { $n }
# Some threads are picked; { $n } is how many.
list-selected = { $n } valittu
list-select-all = Valitse kaikki
list-clear-selection = Tyhjennä valinta
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Valittiin ensimmäinen { $count } keskustelu.
       *[other] Valittiin ensimmäiset { $count } keskustelua.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } keskustelu valittu
       *[other] { $n } keskustelua valittu
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Merkitse valmiiksi
list-move-to-inbox = Siirrä saapuneisiin
list-read-or-unread = Luettu tai lukematon
list-star = Tähti
list-label = Tunniste
list-move-to = Siirrä
list-snooze = Torkuta
list-spam = Roskaposti
list-trash = Roskakori
list-select = Valitse
list-deselect = Poista valinta
list-saving-to-drafts = Tallennetaan luonnoksiin
list-scheduled-to-send = Ajastettu lähetettäväksi
list-remind-if-no-reply = Muistuta, jos ei vastausta 3 päivässä

## Pull to refresh

list-pull-to-refresh = Päivitä vetämällä
list-release-to-refresh = Päivitä päästämällä irti
list-checking-for-mail = Tarkistetaan uusia viestejä…
# Shown when a refresh has finished.
list-pull-done = Valmis

## The list's header

# Filter: every thread.
list-filter-all = Kaikki
# Filter: unread threads only.
list-filter-unread = Lukemattomat
list-filter-needs-reply = Vastattavat
list-compose = Kirjoita
list-new-message = Uusi viesti

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = Ei tuloksia
# { $query } is what was searched for.
list-empty-search-line = Mikään ei vastaa hakua ”{ $query }”.
list-search-for = Tulokset haulle “{ $query }”
list-search-count =
    { $n ->
        [one] { $count } tulos
       *[other] { $count } tulosta
    }
list-search-about =
    { $n ->
        [one] Noin { $count } tulos
       *[other] Noin { $count } tulosta
    }
list-empty-unlisted-title = Kaikki eivät ole vielä täällä
list-empty-unlisted-line = Loppuja ei voitu tarkistaa. Lataa uudelleen yrittääksesi taas.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox } on tyhjä
list-empty-snoozed-line = Paina H ketjun kohdalla siirtääksesi sen syrjään myöhemmäksi.
list-empty-scheduled-line = Myöhemmin lähetettävät viestit odottavat täällä lähtöään.
list-empty-reminders-line = Paina H ja valitse ”Muistuta, jos ei vastausta”, niin saat tiedon, kun kukaan ei vastaa.
list-empty-line = Ketjut näkyvät täällä.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Ei lukemattomia.
        [one] { $count } lukematon keskustelu.
       *[other] { $count } lukematonta keskustelua.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Siirry
# Beside the Return key: it opens the conversation.
list-idle-open = Avaa

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Paina
list-undo-after = kumotaksesi
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Ajastetut
list-mailbox-trash = Roskakori
list-mailbox-spam = Roskaposti
list-mailbox-inbox = Saapuneet
list-mailbox-drafts = Luonnokset
list-mailbox-sent = Lähetetyt
list-mailbox-done = Valmiit

## The list's sections

list-section-starred = TÄHDELLISET
list-section-rest = KAIKKI MUU

## Dragging threads

list-drag-other-account = Nuo keskustelut kuuluvat toiselle tilille.
list-drag-already-in-inbox = Jo saapuneissa.
list-duplicate-also-in = Myös tilillä { $accounts }
