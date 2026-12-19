# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = All { $n } selected
# Some threads are picked; { $n } is how many.
list-selected = { $n } selected
list-select-all = Select all
list-clear-selection = Clear selection
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Selected the first { $count } conversation.
       *[other] Selected the first { $count } conversations.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversation, selected
       *[other] { $n } conversations, selected
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Mark done
list-move-to-inbox = Move to inbox
list-read-or-unread = Read or unread
list-star = Star
list-label = Label
list-move-to = Move to
list-snooze = Snooze
list-spam = Spam
list-trash = Trash
list-select = Select
list-deselect = Deselect
list-saving-to-drafts = Saving to Drafts
list-scheduled-to-send = Scheduled to send
list-remind-if-no-reply = Remind me if no reply in 3 days

## Pull to refresh

list-pull-to-refresh = Pull to refresh
list-release-to-refresh = Release to refresh
list-checking-for-mail = Checking for mail…
# Shown when a refresh has finished.
list-pull-done = Done

## The list's header

# Filter: every thread.
list-filter-all = All
# Filter: unread threads only.
list-filter-unread = Unread
list-filter-needs-reply = Needs reply
list-compose = Compose
list-new-message = New message

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-search-title = No results
# { $query } is what was searched for.
list-empty-search-line = Nothing matches “{ $query }”.
# Above the search's results: what was searched for. { $query } is what was typed.
list-search-for = Results for “{ $query }”
# The search heading's count: how many results there are in all. { $count } is already written with
# thousands separators.
list-search-count =
    { $n ->
        [one] { $count } result
       *[other] { $count } results
    }
# When an account could only estimate it.
list-search-about =
    { $n ->
        [one] About { $count } result
       *[other] About { $count } results
    }
list-empty-unlisted-title = Not all here yet
list-empty-unlisted-line = The rest could not be checked. Reload to try again.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nothing in { $mailbox }
list-empty-snoozed-line = Press H on a thread to put it away until later.
list-empty-scheduled-line = Messages you Send later wait here until they go.
list-empty-reminders-line = Press H and pick “Remind me if no reply” to be told when nobody answers.
list-empty-line = Threads will show up here.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nothing unread.
        [one] One unread conversation.
       *[other] { $count } unread conversations.
    }
# Beside the J and K keys: they move through the list.
list-idle-move = Move
# Beside the Return key: it opens the conversation.
list-idle-open = Open

## Inbox Zero

# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Press
list-undo-after = to undo
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Scheduled
list-mailbox-trash = Trash
list-mailbox-spam = Spam
list-mailbox-inbox = Inbox
list-mailbox-drafts = Drafts
list-mailbox-sent = Sent
list-mailbox-done = Done

## The list's sections

list-section-starred = STARRED
list-section-rest = EVERYTHING ELSE

## Dragging threads

list-drag-other-account = Those conversations belong to another account.
list-drag-already-in-inbox = Already in the inbox.
list-duplicate-also-in = Also in { $accounts }
