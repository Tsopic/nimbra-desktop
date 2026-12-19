# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = O programie Nimbra
menu-app-check-for-updates = Sprawdź uaktualnienia…
menu-app-settings = Ustawienia…
menu-app-hide-nimbra = Ukryj Nimbrę
menu-app-hide-others = Ukryj pozostałe
menu-app-show-all = Pokaż wszystkie
menu-app-quit-nimbra = Zakończ Nimbrę

menu-file = Plik
menu-file-new-message = Nowa wiadomość
menu-file-check-for-mail = Sprawdź pocztę
menu-file-print-conversation = Drukuj wątek…
menu-file-print-this-message = Drukuj tę wiadomość…
menu-file-close-window = Zamknij okno

menu-edit = Edycja
menu-edit-cut = Wytnij
menu-edit-copy = Kopiuj
menu-edit-paste = Wklej
menu-edit-select-all = Zaznacz wszystko
menu-edit-find-mail = Znajdź wiadomości
menu-edit-command-palette = Paleta poleceń…

menu-view = Widok
menu-view-show-or-hide-sidebar = Pokaż lub ukryj pasek boczny
menu-view-show-or-hide-list = Pokaż lub ukryj listę
menu-view-original-formatting-or-reader = Oryginalne formatowanie lub czytnik
menu-view-default-text-size = Domyślny rozmiar tekstu
menu-view-bigger-text = Większy tekst
menu-view-smaller-text = Mniejszy tekst
menu-view-actual-size = Rzeczywisty rozmiar
menu-view-zoom-in = Powiększ
menu-view-zoom-out = Pomniejsz

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Wygląd
menu-appearance-system = Systemowy
menu-appearance-light = Jasny
menu-appearance-dark = Ciemny
menu-appearance-switch-light-and-dark = Przełącz jasny i ciemny

menu-message = Wiadomość
menu-message-reply = Odpowiedz
menu-message-reply-all = Odpowiedz wszystkim
menu-message-forward = Przekaż dalej
menu-message-forward-as-attachment = Przekaż jako załącznik
menu-message-mark-done = Oznacz jako gotowe
menu-message-mark-read-or-unread = Oznacz jako przeczytane lub nie
menu-message-star = Oznacz gwiazdką
menu-message-snooze = Odłóż…
menu-message-move-to = Przenieś do…
menu-message-move-to-trash = Przenieś do kosza
menu-message-report-spam = Zgłoś spam
menu-message-undo = Cofnij

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Okno
menu-window-minimize = Minimalizuj
menu-window-close-window = Zamknij okno

menu-window-button-minimize = Minimalizuj
menu-window-button-maximize = Maksymalizuj
menu-window-button-restore = Przywróć

menu-help = Pomoc
menu-help-report-a-problem = Zgłoś problem…
menu-help-keyboard-shortcuts = Skróty klawiszowe
menu-help-release-notes = Informacje o wersji
menu-help-diagnostics = Diagnostyka…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nowa wiadomość
menu-dock-inbox = Odebrane
menu-dock-starred = Oznaczone gwiazdką
menu-dock-snoozed = Odłożone
menu-dock-drafts = Wersje robocze
menu-dock-sent = Wysłane

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Wpisz polecenie, skrzynkę lub słowa do wyszukania
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Folder lub etykieta
        [one] Folder lub etykieta
        [few] Folder lub etykieta dla { $n } wątków
        [many] Folder lub etykieta dla { $n } wątków
       *[other] Folder lub etykieta dla { $n } wątku
    }
palette-move-to = Przenieś do…
palette-label = Etykieta…
palette-hide-images = Ukryj obrazy w widoku czytnika
palette-show-images = Pokaż obrazy w widoku czytnika
palette-snooze = Odłóż…
palette-all-inboxes = Wszystkie odebrane
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = Szukaj w poczcie „{ $words }”
palette-inbox = Odebrane
palette-spam = Spam
palette-new-folder = Nowy folder…
palette-new-label = Nowa etykieta…
# Group headings, shown in capitals.
palette-head-conversation = Ten wątek
palette-head-commands = Polecenia
palette-head-go-to = Przejdź do
palette-head-mail = Poczta
palette-head-recent = Ostatnie
palette-head-move-to = Przenieś do
palette-head-everywhere = Wszędzie
# The badge before the field in Move to.
palette-move-to-badge = Przenieś do
palette-nowhere = Na razie nie ma dokąd tego przenieść.
palette-no-matches = Brak wyników
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Przenieś
palette-enter-open = Otwórz
palette-enter-search = Szukaj
palette-enter-run = Uruchom
palette-hint-navigate = Nawigacja
palette-hint-commands = Polecenia
palette-hint-close = Zamknij

menu-message-view-source = Pokaż źródło (.eml)
palette-view-source = Pokaż surową wiadomość (.eml)
palette-copy-source = Kopiuj surową wiadomość (.eml)
