# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Om Nimbra
menu-app-check-for-updates = Se etter oppdateringer…
menu-app-settings = Innstillinger…
menu-app-hide-nimbra = Skjul Nimbra
menu-app-hide-others = Skjul andre
menu-app-show-all = Vis alle
menu-app-quit-nimbra = Avslutt Nimbra

menu-file = Arkiv
menu-file-new-message = Ny melding
menu-file-check-for-mail = Se etter e-post
menu-file-print-conversation = Skriv ut samtale…
menu-file-print-this-message = Skriv ut denne meldingen…
menu-file-close-window = Lukk vindu

menu-edit = Rediger
menu-edit-cut = Klipp ut
menu-edit-copy = Kopier
menu-edit-paste = Lim inn
menu-edit-select-all = Marker alt
menu-edit-find-mail = Finn e-post
menu-edit-command-palette = Kommandopalett…

menu-view = Vis
menu-view-show-or-hide-sidebar = Vis eller skjul sidepanel
menu-view-show-or-hide-list = Vis eller skjul liste
menu-view-original-formatting-or-reader = Original formatering eller lesevisning
menu-view-default-text-size = Standard tekststørrelse
menu-view-bigger-text = Større tekst
menu-view-smaller-text = Mindre tekst
menu-view-actual-size = Faktisk størrelse
menu-view-zoom-in = Zoom inn
menu-view-zoom-out = Zoom ut

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Utseende
menu-appearance-system = System
menu-appearance-light = Lyst
menu-appearance-dark = Mørkt
menu-appearance-switch-light-and-dark = Bytt mellom lyst og mørkt

menu-message = Melding
menu-message-reply = Svar
menu-message-reply-all = Svar alle
menu-message-forward = Videresend
menu-message-forward-as-attachment = Videresend som vedlegg
menu-message-mark-done = Marker som ferdig
menu-message-mark-read-or-unread = Marker som lest eller ulest
menu-message-star = Stjernemerk
menu-message-snooze = Slumre…
menu-message-move-to = Flytt til…
menu-message-move-to-trash = Flytt til papirkurven
menu-message-report-spam = Rapporter som søppelpost
menu-message-undo = Angre

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Vindu
menu-window-minimize = Minimer
menu-window-close-window = Lukk vindu

menu-window-button-minimize = Minimer
menu-window-button-maximize = Maksimer
menu-window-button-restore = Gjenopprett

menu-help = Hjelp
menu-help-report-a-problem = Rapporter et problem…
menu-help-keyboard-shortcuts = Tastatursnarveier
menu-help-release-notes = Versjonsmerknader
menu-help-diagnostics = Diagnose…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Ny melding
menu-dock-inbox = Innboks
menu-dock-starred = Stjernemerket
menu-dock-snoozed = Slumret
menu-dock-drafts = Utkast
menu-dock-sent = Sendt

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Skriv en kommando, en postboks eller ord å søke etter
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Mappe eller etikett
        [one] Mappe eller etikett
       *[other] Mappe eller etikett for { $n } samtaler
    }
palette-move-to = Flytt til…
palette-label = Etikett…
palette-hide-images = Skjul bilder i lesevisning
palette-show-images = Vis bilder i lesevisning
palette-snooze = Slumre…
palette-all-inboxes = Alle innbokser
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = Søk i e-post etter «{ $words }»
palette-inbox = Innboks
palette-spam = Søppelpost
palette-new-folder = Ny mappe…
palette-new-label = Ny etikett…
# Group headings, shown in capitals.
palette-head-conversation = Denne samtalen
palette-head-commands = Kommandoer
palette-head-go-to = Gå til
palette-head-mail = E-post
palette-head-recent = Nylige
palette-head-move-to = Flytt til
palette-head-everywhere = Overalt
# The badge before the field in Move to.
palette-move-to-badge = Flytt til
palette-nowhere = Ingen steder å flytte dette til ennå.
palette-no-matches = Ingen treff
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Flytt
palette-enter-open = Åpne
palette-enter-search = Søk
palette-enter-run = Kjør
palette-hint-navigate = Naviger
palette-hint-commands = Kommandoer
palette-hint-close = Lukk

menu-message-view-source = Vis kildekode (.eml)
palette-view-source = Vis rå melding (.eml)
palette-copy-source = Kopier rå melding (.eml)
