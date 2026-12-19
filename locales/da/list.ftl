# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } valgt
# Some threads are picked; { $n } is how many.
list-selected = { $n } valgt
list-select-all = Vælg alle
list-clear-selection = Ryd valg
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Den første { $count } samtale er valgt.
       *[other] De første { $count } samtaler er valgt.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } samtale valgt
       *[other] { $n } samtaler valgt
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marker som færdig
list-move-to-inbox = Flyt til indbakke
list-read-or-unread = Læst eller ulæst
list-star = Stjernemarker
list-label = Etiket
list-move-to = Flyt til
list-snooze = Udsæt
list-spam = Spam
list-trash = Papirkurv
list-select = Vælg
list-deselect = Fravælg
list-saving-to-drafts = Gemmer i Kladder
list-scheduled-to-send = Planlagt til afsendelse
list-remind-if-no-reply = Påmind mig, hvis intet svar om 3 dage

## Pull to refresh

list-pull-to-refresh = Træk for at opdatere
list-release-to-refresh = Slip for at opdatere
list-checking-for-mail = Tjekker for ny mail…
# Shown when a refresh has finished.
list-pull-done = Færdig

## The list's header

# Filter: every thread.
list-filter-all = Alle
# Filter: unread threads only.
list-filter-unread = Ulæste
list-filter-needs-reply = Mangler svar
list-compose = Skriv
list-new-message = Ny besked

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = Ingen resultater
# { $query } is what was searched for.
list-empty-search-line = Intet matcher “{ $query }”.
list-search-for = Resultater for “{ $query }”
list-search-count =
    { $n ->
        [one] { $count } resultat
       *[other] { $count } resultater
    }
list-search-about =
    { $n ->
        [one] Ca. { $count } resultat
       *[other] Ca. { $count } resultater
    }
list-empty-unlisted-title = Ikke alt er her endnu
list-empty-unlisted-line = Resten kunne ikke tjekkes. Genindlæs for at prøve igen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Intet i { $mailbox }
list-empty-snoozed-line = Tryk på H på en tråd for at lægge den væk til senere.
list-empty-scheduled-line = Beskeder, du sender senere, venter her, indtil de sendes.
list-empty-reminders-line = Tryk på H, og vælg “Påmind mig, hvis intet svar” for at få besked, når ingen svarer.
list-empty-line = Tråde vises her.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Intet ulæst.
        [one] { $count } ulæst samtale.
       *[other] { $count } ulæste samtaler.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Naviger
# Beside the Return key: it opens the conversation.
list-idle-open = Åbn

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Tryk på
list-undo-after = for at fortryde
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Planlagt
list-mailbox-trash = Papirkurv
list-mailbox-spam = Spam
list-mailbox-inbox = Indbakke
list-mailbox-drafts = Kladder
list-mailbox-sent = Sendt
list-mailbox-done = Færdig

## The list's sections

list-section-starred = STJERNEMARKERET
list-section-rest = ALT ANDET

## Dragging threads

list-drag-other-account = De samtaler hører til en anden konto.
list-drag-already-in-inbox = Allerede i indbakken.
list-duplicate-also-in = Også i { $accounts }
