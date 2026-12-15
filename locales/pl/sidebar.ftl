# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Pokaż lub ukryj pasek boczny
sidebar-back = Wstecz
sidebar-forward = Dalej
sidebar-check-mail = Sprawdź pocztę

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · oczekuje: { $n }
sidebar-offline-detail = Zmiany są zachowywane i wysyłane, gdy połączenie wróci

## Search field

sidebar-search = Szukaj w poczcie
sidebar-clear-search = Wyczyść wyszukiwanie

## Section titles, drawn in capitals

sidebar-section-split = PODZIELONA SKRZYNKA
sidebar-section-accounts = KONTA
sidebar-section-mailbox = SKRZYNKA
sidebar-section-labels = ETYKIETY
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = FOLDERY

## Rows

sidebar-all-inboxes = Wszystkie odebrane
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Ukryte: { $n }
sidebar-hide-again = Ukryj je ponownie
sidebar-new-label = Nowa etykieta
sidebar-new-folder = Nowy folder
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Pokaż etykiety w środku
sidebar-show-folders-inside = Pokaż foldery w środku
sidebar-hide-labels-inside = Ukryj etykiety w środku
sidebar-hide-folders-inside = Ukryj foldery w środku

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Zespół
sidebar-demo-calendar = Kalendarz
sidebar-demo-newsletters = Newslettery
sidebar-demo-other = Inne
sidebar-demo-product = Produkt
sidebar-demo-design = Projekt
sidebar-demo-finance = Finanse
sidebar-demo-travel = Podróże
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Praca · 3 konta

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Uruchom ponownie
sidebar-update-install = Uaktualnij
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } jest gotowa
sidebar-update-available = Dostępna jest Nimbra { $version }
sidebar-update-restart-detail = Uruchom Nimbrę ponownie, aby uaktualnić
sidebar-update-install-detail = Zainstaluj uaktualnienie
# $version is the version just installed.
sidebar-just-updated = Uaktualniono do Nimbry { $version }
sidebar-read-changelog = Przeczytaj listę zmian
sidebar-open-release-notes = Otwórz informacje o wersji
sidebar-dismiss = Zamknij

## The Settings row at the bottom

sidebar-settings = Ustawienia
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } konto
        [few] { $n } konta
        [many] { $n } kont
       *[other] { $n } konta
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Pobieranie poczty
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Poczta jest zapisywana na tym komputerze, aby można ją było otwierać i przeszukiwać bez serwera
sidebar-downloaded = Poczta pobrana

sidebar-polling = Okresowe sprawdzanie
sidebar-push-connecting = Łączenie
sidebar-push-retrying = Ponowne łączenie
sidebar-ws-listening = Oczekiwanie na nową pocztę przez WebSocket
sidebar-sse-listening = Oczekiwanie na nową pocztę przez SSE
sidebar-last-inbox-push = Ostatnie powiadomienie push z nową pocztą: { $time }
sidebar-sync-starting = Synchronizowanie
sidebar-sync-count = { $n ->
    [one] Zsynchronizowano { $count } wątek
    [few] Zsynchronizowano { $count } wątki
    [many] Zsynchronizowano { $count } wątków
   *[other] Zsynchronizowano { $count } wątku
}
