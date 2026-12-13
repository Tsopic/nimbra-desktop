# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nowa wiadomość
compose-reply = Odpowiedź
compose-pill-draft = Wersja robocza

# Fields
compose-from = Od
compose-from-tip = Wyślij z innego adresu
compose-to = Do
compose-cc = DW
compose-bcc = UDW
compose-subject = Temat
compose-body-placeholder = Napisz wiadomość…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = DW UDW
compose-add-cc-bcc = Dodaj DW i UDW
compose-hide-cc-bcc = Ukryj DW i UDW
compose-moving-attachments = Przenoszenie załączników…

# The formatting toolbar (tooltips).
compose-format-bold = Pogrubienie
compose-format-italic = Kursywa
compose-format-underline = Podkreślenie
compose-format-link = Link
compose-format-bullets = Lista punktowana
compose-format-numbers = Lista numerowana
compose-format-quote = Cytat
compose-format-clear = Wyczyść formatowanie

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Wysuń
compose-dock = Pod wątkiem
compose-open-window = Otwórz w osobnym oknie
compose-close = Zamknij
compose-back-into-window = Z powrotem do okna

# Attachments
compose-attach = Załącz
compose-attach-files = Załącz pliki
compose-preview-file = Podgląd
compose-remove-file = Usuń
compose-files-fold = Pokaż jeden wiersz
compose-files-unfold = Pokaż wszystkie załączniki
compose-no-folders = Nie można załączać folderów. Najpierw je spakuj.
compose-too-large = Załączniki mogą mieć łącznie 25 MB.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Wysyłanie…
compose-status-saving = Zapisywanie…
compose-status-saved = Zapisano w wersjach roboczych
compose-status-sample = Tryb przykładowy: nic nie jest wysyłane.
compose-status-drop = Upuść tu pliki, aby je załączyć.
compose-discard-draft = Odrzuć wersję roboczą
compose-send-later = Wyślij później
compose-send-later-tip = Wysyłane przez Nimbrę na tym { -device }, gdy jest uruchomiona
compose-send = Wyślij

# Asked when a composer with something written is closed.
compose-save-title = Zapisać wersję roboczą?
compose-save-detail = Zachowaj ją w wersjach roboczych, by dokończyć później, albo odrzuć napisany tekst.
compose-discard = Odrzuć
compose-cancel = Anuluj
compose-save-draft = Zapisz wersję roboczą

# Notices and errors
compose-draft-discarded = Odrzucono wersję roboczą
compose-desk-busy = Najpierw dokończ wiadomość w tamtym oknie, a potem wstaw tę z powrotem.
compose-not-connected = To konto nie jest jeszcze połączone. Spróbuj ponownie za chwilę.
compose-sample-mode-drafts = Tryb przykładowy: wersje robocze nie są zapisywane.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Nie zapisano wersji roboczej: { $error }
compose-not-deleted = Nie usunięto wersji roboczej: { $error }
compose-from-not-changed = Nie zmieniono nadawcy: nie udało się odczytać załączników ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }” wymaga uwagi: { $error }
compose-still-saving = Ta wersja robocza wciąż się zapisuje. Spróbuj ponownie za chwilę.
compose-draft-deleted-elsewhere = Ta wersja robocza została usunięta na innym urządzeniu. Pisz dalej, aby zapisać ją jako nową.
compose-draft-gone-on-send = Nie wysłano: ta wersja robocza została wysłana lub usunięta na innym urządzeniu. Wyślij ponownie, aby wysłać ją jako nową wiadomość.
compose-sent-elsewhere = Ta wiadomość została już wysłana z innego urządzenia. Pisz dalej, aby zapisać zmiany jako nową wersję roboczą.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Wklej lub napisz kod HTML podpisu
compose-editor-signature-tip = Wybierz podpis
compose-editor-signature-add = Dodaj podpis
compose-editor-signature-edited = Edytowano
compose-editor-quote-tip = Pokaż cytowaną wiadomość
compose-editor-link-placeholder = Wklej lub wpisz link i naciśnij { $os ->
        [macos] Return
       *[other] Enter
    }
