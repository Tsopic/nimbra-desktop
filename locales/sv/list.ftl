# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alla { $n } markerade
# Some threads are picked; { $n } is how many.
list-selected = { $n } markerade
list-select-all = Markera alla
list-clear-selection = Avmarkera
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Markerade den första { $count } konversationen.
       *[other] Markerade de första { $count } konversationerna.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } konversation markerad
       *[other] { $n } konversationer markerade
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Markera som klar
list-move-to-inbox = Flytta till inkorgen
list-read-or-unread = Läst eller oläst
list-star = Stjärnmärk
list-label = Etikett
list-move-to = Flytta till
list-snooze = Snooza
list-spam = Skräppost
list-trash = Papperskorg
list-select = Markera
list-deselect = Avmarkera
list-saving-to-drafts = Sparar i Utkast
list-scheduled-to-send = Schemalagt att skickas
list-remind-if-no-reply = Påminn mig om inget svar inom 3 dagar

## Pull to refresh

list-pull-to-refresh = Dra för att uppdatera
list-release-to-refresh = Släpp för att uppdatera
list-checking-for-mail = Hämtar ny post…
# Shown when a refresh has finished.
list-pull-done = Klart

## The list's header

# Filter: every thread.
list-filter-all = Alla
# Filter: unread threads only.
list-filter-unread = Olästa
list-filter-needs-reply = Behöver svar
list-compose = Skriv
list-new-message = Nytt meddelande

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = Inga resultat
# { $query } is what was searched for.
list-empty-search-line = Inget matchar ”{ $query }”.
list-search-for = Resultat för “{ $query }”
list-search-count =
    { $n ->
        [one] { $count } resultat
       *[other] { $count } resultat
    }
list-search-about =
    { $n ->
        [one] Cirka { $count } resultat
       *[other] Cirka { $count } resultat
    }
list-empty-unlisted-title = Allt är inte här än
list-empty-unlisted-line = Resten kunde inte kontrolleras. Läs in igen för att försöka på nytt.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Inget i { $mailbox }
list-empty-snoozed-line = Tryck på H på en tråd för att lägga undan den till senare.
list-empty-scheduled-line = Meddelanden du skickar senare väntar här tills de går iväg.
list-empty-reminders-line = Tryck på H och välj ”Påminn mig om inget svar” för att få veta när ingen svarar.
list-empty-line = Trådar visas här.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Inget oläst.
        [one] { $count } oläst konversation.
       *[other] { $count } olästa konversationer.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Navigera
# Beside the Return key: it opens the conversation.
list-idle-open = Öppna

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Tryck på
list-undo-after = för att ångra
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Schemalagt
list-mailbox-trash = Papperskorg
list-mailbox-spam = Skräppost
list-mailbox-inbox = Inkorg
list-mailbox-drafts = Utkast
list-mailbox-sent = Skickat
list-mailbox-done = Klart

## The list's sections

list-section-starred = STJÄRNMÄRKT
list-section-rest = ALLT ANNAT

## Dragging threads

list-drag-other-account = De konversationerna hör till ett annat konto.
list-drag-already-in-inbox = Redan i inkorgen.
list-duplicate-also-in = Även i { $accounts }
