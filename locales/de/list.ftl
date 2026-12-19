# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } ausgewählt
# Some threads are picked; { $n } is how many.
list-selected = { $n } ausgewählt
list-select-all = Alle auswählen
list-clear-selection = Auswahl aufheben
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Die erste { $count } Konversation wurde ausgewählt.
       *[other] Die ersten { $count } Konversationen wurden ausgewählt.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } Konversation ausgewählt
       *[other] { $n } Konversationen ausgewählt
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Als erledigt markieren
list-move-to-inbox = In den Posteingang
list-read-or-unread = Gelesen oder ungelesen
list-star = Mit Stern markieren
list-label = Label
list-move-to = Verschieben nach
list-snooze = Zurückstellen
list-spam = Spam
list-trash = Papierkorb
list-select = Auswählen
list-deselect = Abwählen
list-saving-to-drafts = Wird in Entwürfen gespeichert
list-scheduled-to-send = Zum Senden geplant
list-remind-if-no-reply = Erinnern, wenn nach 3 Tagen keine Antwort kam

## Pull to refresh

list-pull-to-refresh = Zum Aktualisieren ziehen
list-release-to-refresh = Zum Aktualisieren loslassen
list-checking-for-mail = Suche nach E-Mails …
# Shown when a refresh has finished.
list-pull-done = Fertig

## The list's header

# Filter: every thread.
list-filter-all = Alle
# Filter: unread threads only.
list-filter-unread = Ungelesen
list-filter-needs-reply = Antwort offen
list-compose = Verfassen
list-new-message = Neue E-Mail

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = Keine Ergebnisse
# { $query } is what was searched for.
list-empty-search-line = Nichts passt zu „{ $query }“.
list-search-for = Ergebnisse für „{ $query }“
list-search-count =
    { $n ->
        [one] { $count } Ergebnis
       *[other] { $count } Ergebnisse
    }
list-search-about =
    { $n ->
        [one] Etwa { $count } Ergebnis
       *[other] Etwa { $count } Ergebnisse
    }
list-empty-unlisted-title = Noch nicht alles da
list-empty-unlisted-line = Der Rest konnte nicht abgerufen werden. Neu laden, um es erneut zu versuchen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nichts in { $mailbox }
list-empty-snoozed-line = Drück H in einer Konversation, um sie für später zurückzustellen.
list-empty-scheduled-line = Nachrichten, die du später sendest, warten hier, bis sie rausgehen.
list-empty-reminders-line = Drück H und wähle „Nur ohne Antwort“, um erinnert zu werden, wenn niemand antwortet.
list-empty-line = Konversationen erscheinen hier.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nichts ungelesen.
        [one] { $count } ungelesene Konversation.
       *[other] { $count } ungelesene Konversationen.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Navigieren
# Beside the Return key: it opens the conversation.
list-idle-open = Öffnen

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Drück
list-undo-after = zum Widerrufen
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Geplant
list-mailbox-trash = Papierkorb
list-mailbox-spam = Spam
list-mailbox-inbox = Posteingang
list-mailbox-drafts = Entwürfe
list-mailbox-sent = Gesendet
list-mailbox-done = Erledigt

## The list's sections

list-section-starred = MARKIERT
list-section-rest = ALLES ANDERE

## Dragging threads

list-drag-other-account = Diese Konversationen gehören zu einem anderen Konto.
list-drag-already-in-inbox = Bereits im Posteingang.
list-duplicate-also-in = Auch in { $accounts }
