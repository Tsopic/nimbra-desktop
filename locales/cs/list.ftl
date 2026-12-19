# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Vybráno vše: { $n }
# Some threads are picked; { $n } is how many.
list-selected = Vybráno: { $n }
list-select-all = Vybrat vše
list-clear-selection = Zrušit výběr
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Vybrána první { $count } konverzace.
        [few] Vybrány první { $count } konverzace.
        [many] Vybráno prvních { $count } konverzace.
       *[other] Vybráno prvních { $count } konverzací.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } vybraná konverzace
        [few] { $n } vybrané konverzace
        [many] { $n } vybrané konverzace
       *[other] { $n } vybraných konverzací
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Označit jako hotové
list-move-to-inbox = Přesunout do doručené pošty
list-read-or-unread = Přečtené nebo nepřečtené
list-star = Hvězdička
list-label = Štítek
list-move-to = Přesunout do
list-snooze = Odložit
list-spam = Spam
list-trash = Koš
list-select = Vybrat
list-deselect = Zrušit výběr
list-saving-to-drafts = Ukládání do konceptů
list-scheduled-to-send = Naplánováno k odeslání
list-remind-if-no-reply = Připomenout, když do 3 dnů nikdo neodpoví

## Pull to refresh

list-pull-to-refresh = Táhni pro obnovení
list-release-to-refresh = Pusť pro obnovení
list-checking-for-mail = Kontrola pošty…
# Shown when a refresh has finished.
list-pull-done = Hotovo

## The list's header

# Filter: every thread.
list-filter-all = Vše
# Filter: unread threads only.
list-filter-unread = Nepřečtené
list-filter-needs-reply = Vyžaduje odpověď
list-compose = Napsat
list-new-message = Nová zpráva

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = Žádné výsledky
# { $query } is what was searched for.
list-empty-search-line = „{ $query }“ nic neodpovídá.
list-search-for = Výsledky pro „{ $query }“
list-search-count =
    { $n ->
        [one] { $count } výsledek
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledků
    }
list-search-about =
    { $n ->
        [one] Přibližně { $count } výsledek
        [few] Přibližně { $count } výsledky
        [many] Přibližně { $count } výsledku
       *[other] Přibližně { $count } výsledků
    }
list-empty-unlisted-title = Ještě tu není vše
list-empty-unlisted-line = Zbytek nešlo zkontrolovat. Načti znovu a zkus to ještě jednou.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Ve schránce { $mailbox } nic není
list-empty-snoozed-line = Stiskni H na vláknu a odlož ho na později.
list-empty-scheduled-line = Zprávy odeslané později tu čekají, než odejdou.
list-empty-reminders-line = Stiskni H a vyber „Připomenout, když nikdo neodpoví“ a dostaneš upozornění, když se nikdo neozve.
list-empty-line = Vlákna se zobrazí tady.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nic nepřečteného.
        [one] { $count } nepřečtená konverzace.
        [few] { $count } nepřečtené konverzace.
        [many] { $count } nepřečtené konverzace.
       *[other] { $count } nepřečtených konverzací.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Procházet
# Beside the Return key: it opens the conversation.
list-idle-open = Otevřít

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Stiskni
list-undo-after = pro vrácení
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Naplánované
list-mailbox-trash = Koš
list-mailbox-spam = Spam
list-mailbox-inbox = Doručená pošta
list-mailbox-drafts = Koncepty
list-mailbox-sent = Odeslané
list-mailbox-done = Hotovo

## The list's sections

list-section-starred = S HVĚZDIČKOU
list-section-rest = VŠE OSTATNÍ

## Dragging threads

list-drag-other-account = Tyto konverzace patří k jinému účtu.
list-drag-already-in-inbox = Už je v doručené poště.
list-duplicate-also-in = Také v { $accounts }
