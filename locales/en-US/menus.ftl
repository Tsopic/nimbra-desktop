# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = About Nimbra
menu-app-check-for-updates = Check for Updates…
menu-app-settings = Settings…
menu-app-hide-nimbra = Hide Nimbra
menu-app-hide-others = Hide Others
menu-app-show-all = Show All
menu-app-quit-nimbra = Quit Nimbra

menu-file = File
menu-file-new-message = New Message
menu-file-check-for-mail = Check for Mail
menu-file-print-conversation = Print Conversation…
menu-file-print-this-message = Print This Message…
menu-file-close-window = Close Window

menu-edit = Edit
menu-edit-cut = Cut
menu-edit-copy = Copy
menu-edit-paste = Paste
menu-edit-select-all = Select All
menu-edit-find-mail = Find Mail
menu-edit-command-palette = Command Palette…

menu-view = View
menu-view-show-or-hide-sidebar = Show or Hide Sidebar
menu-view-show-or-hide-list = Show or Hide List
menu-view-original-formatting-or-reader = Original Formatting or Reader
menu-view-default-text-size = Default Text Size
menu-view-bigger-text = Bigger Text
menu-view-smaller-text = Smaller Text
menu-view-actual-size = Actual Size
menu-view-zoom-in = Zoom In
menu-view-zoom-out = Zoom Out

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Appearance
menu-appearance-system = System
menu-appearance-light = Light
menu-appearance-dark = Dark
menu-appearance-switch-light-and-dark = Switch Light and Dark

menu-message = Message
menu-message-reply = Reply
menu-message-reply-all = Reply All
menu-message-forward = Forward
menu-message-forward-as-attachment = Forward as Attachment
menu-message-mark-done = Mark Done
menu-message-mark-read-or-unread = Mark Read or Unread
menu-message-star = Star
menu-message-snooze = Snooze…
menu-message-move-to = Move To…
menu-message-move-to-trash = Move to Trash
menu-message-report-spam = Report Spam
menu-message-undo = Undo

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Window
menu-window-minimize = Minimize
menu-window-close-window = Close Window

# The buttons at the right end of a window's top bar on Linux, where the desktop draws
# no title bar (GNOME): beside the close button, named like Close Window above.
menu-window-button-minimize = Minimize
menu-window-button-maximize = Maximize
menu-window-button-restore = Restore

menu-help = Help
menu-help-report-a-problem = Report a Problem…
menu-help-keyboard-shortcuts = Keyboard Shortcuts
menu-help-release-notes = Release Notes
menu-help-diagnostics = Diagnostics…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = New Message
menu-dock-inbox = Inbox
menu-dock-starred = Starred
menu-dock-snoozed = Snoozed
menu-dock-drafts = Drafts
menu-dock-sent = Sent

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Type a command, a mailbox or words to search
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Folder or label
        [one] Folder or label
       *[other] Folder or label for { $n } conversations
    }
palette-move-to = Move to…
palette-label = Label…
# Command palette: turns images in reader mode off, or on again (a setting, kept).
palette-hide-images = Hide images in reader mode
palette-show-images = Show images in reader mode
palette-snooze = Snooze…
palette-all-inboxes = All inboxes
# Beside an account's row, dimmed.
palette-account = Account
# The last row while typing; $words is what was typed.
palette-search-mail = Search mail for “{ $words }”
palette-inbox = Inbox
palette-spam = Spam
palette-new-folder = New folder…
palette-new-label = New label…
# Group headings, shown in capitals.
palette-head-conversation = This conversation
palette-head-commands = Commands
palette-head-go-to = Go to
palette-head-mail = Mail
palette-head-recent = Recent
palette-head-move-to = Move to
palette-head-everywhere = Everywhere
# The badge before the field in Move to.
palette-move-to-badge = Move to
palette-nowhere = Nowhere to move this to yet.
palette-no-matches = No matches
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Move
palette-enter-open = Open
palette-enter-search = Search
palette-enter-run = Run
palette-hint-navigate = Navigate
palette-hint-commands = Commands
palette-hint-close = Close

menu-message-view-source = View Source (.eml)
palette-view-source = View raw message (.eml)
palette-copy-source = Copy raw message (.eml)
