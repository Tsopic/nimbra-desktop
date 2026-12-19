# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Om Nimbra
menu-app-check-for-updates = Sök efter uppdateringar…
menu-app-settings = Inställningar…
menu-app-hide-nimbra = Göm Nimbra
menu-app-hide-others = Göm övriga
menu-app-show-all = Visa alla
menu-app-quit-nimbra = Avsluta Nimbra

menu-file = Arkiv
menu-file-new-message = Nytt meddelande
menu-file-check-for-mail = Hämta ny post
menu-file-print-conversation = Skriv ut konversation…
menu-file-print-this-message = Skriv ut det här meddelandet…
menu-file-close-window = Stäng fönster

menu-edit = Redigera
menu-edit-cut = Klipp ut
menu-edit-copy = Kopiera
menu-edit-paste = Klistra in
menu-edit-select-all = Markera allt
menu-edit-find-mail = Sök e-post
menu-edit-command-palette = Kommandopalett…

menu-view = Innehåll
menu-view-show-or-hide-sidebar = Visa eller göm sidofält
menu-view-show-or-hide-list = Visa eller göm lista
menu-view-original-formatting-or-reader = Originalformat eller läsläge
menu-view-default-text-size = Standardtextstorlek
menu-view-bigger-text = Större text
menu-view-smaller-text = Mindre text
menu-view-actual-size = Verklig storlek
menu-view-zoom-in = Zooma in
menu-view-zoom-out = Zooma ut

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Utseende
menu-appearance-system = System
menu-appearance-light = Ljust
menu-appearance-dark = Mörkt
menu-appearance-switch-light-and-dark = Växla mellan ljust och mörkt

menu-message = Meddelande
menu-message-reply = Svara
menu-message-reply-all = Svara alla
menu-message-forward = Vidarebefordra
menu-message-forward-as-attachment = Vidarebefordra som bilaga
menu-message-mark-done = Markera som klar
menu-message-mark-read-or-unread = Markera som läst eller oläst
menu-message-star = Stjärnmärk
menu-message-snooze = Snooza…
menu-message-move-to = Flytta till…
menu-message-move-to-trash = Flytta till papperskorgen
menu-message-report-spam = Rapportera som skräppost
menu-message-undo = Ångra

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Fönster
menu-window-minimize = Minimera
menu-window-close-window = Stäng fönster

menu-window-button-minimize = Minimera
menu-window-button-maximize = Maximera
menu-window-button-restore = Återställ

menu-help = Hjälp
menu-help-report-a-problem = Rapportera ett problem…
menu-help-keyboard-shortcuts = Kortkommandon
menu-help-release-notes = Versionsinformation
menu-help-diagnostics = Diagnostik…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nytt meddelande
menu-dock-inbox = Inkorg
menu-dock-starred = Stjärnmärkt
menu-dock-snoozed = Snoozat
menu-dock-drafts = Utkast
menu-dock-sent = Skickat

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Skriv ett kommando, en brevlåda eller ord att söka efter
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Mapp eller etikett
        [one] Mapp eller etikett
       *[other] Mapp eller etikett för { $n } konversationer
    }
palette-move-to = Flytta till…
palette-label = Etikett…
palette-hide-images = Dölj bilder i läsläge
palette-show-images = Visa bilder i läsläge
palette-snooze = Snooza…
palette-all-inboxes = Alla inkorgar
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = Sök i e-post efter ”{ $words }”
palette-inbox = Inkorg
palette-spam = Skräppost
palette-new-folder = Ny mapp…
palette-new-label = Ny etikett…
# Group headings, shown in capitals.
palette-head-conversation = Den här konversationen
palette-head-commands = Kommandon
palette-head-go-to = Gå till
palette-head-mail = E-post
palette-head-recent = Senaste
palette-head-move-to = Flytta till
palette-head-everywhere = Överallt
# The badge before the field in Move to.
palette-move-to-badge = Flytta till
palette-nowhere = Det finns ingenstans att flytta det här än.
palette-no-matches = Inga träffar
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Flytta
palette-enter-open = Öppna
palette-enter-search = Sök
palette-enter-run = Kör
palette-hint-navigate = Navigera
palette-hint-commands = Kommandon
palette-hint-close = Stäng

menu-message-view-source = Visa källkod (.eml)
palette-view-source = Visa rått meddelande (.eml)
palette-copy-source = Kopiera rått meddelande (.eml)
