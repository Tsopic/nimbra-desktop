jmap-submission-status = Stan dostarczenia
jmap-submission-state = { $state ->
    [pending] Wiadomość czeka na serwerze pocztowym do wyznaczonego czasu. Nadal można ją anulować.
    [final] Serwer pocztowy przekazał wiadomość do wysłania.
    [canceled] Anulowano na serwerze pocztowym.
    [unavailable] Serwer pocztowy nie podaje już jej stanu. Nie zostanie stąd wysłana ponownie: sprawdź Wysłane.
    [notSubmitted] Serwer pocztowy nie przyjął wiadomości. Nie została wysłana.
   *[other] Oczekiwanie na odpowiedź serwera pocztowego. W tym czasie wiadomość nie jest stąd wysyłana ponownie.
}
jmap-submission-recipient = { $recipient }: { $delivered ->
    [yes] dostarczono
    [no] odrzucono
    [queued] w kolejce
   *[other] brak danych o dostarczeniu
}
jmap-submission-reply = { $line } ({ $reply })
jmap-submission-local = Wysyłanie zaplanowano na tym urządzeniu. Pozostaw Nimbrę otwartą, aby wysłać wiadomość.
jmap-submission-uncertain = Podjęto próbę wysłania z tego urządzenia i wiadomość mogła zostać wysłana. Próba nie zostanie ponowiona: sprawdź Wysłane, a następnie anuluj zaplanowane wysyłanie.
jmap-submission-error = { $error }
jmap-submission-scheduled = Wysyłanie zaplanowano na { $when } na serwerze pocztowym. Wiadomość zostanie wysłana nawet przy zamkniętej Nimbrze.
jmap-submission-device = Serwer pocztowy nie mógł teraz przyjąć „{ $subject }” ({ $error }), więc wiadomość zostanie wysłana z tego urządzenia o wyznaczonym czasie. Pozostaw Nimbrę otwartą.
jmap-submission-refused = Nie zaplanowano wysyłania „{ $subject }”: { $error } Wiadomość jest w folderze Wersje robocze.
jmap-submission-unknown = Nie nadeszła odpowiedź serwera pocztowego dotycząca „{ $subject }”. Wiadomość nie zostanie stąd wysłana ponownie, dopóki serwer nie poinformuje o jej stanie.
jmap-submission-undelivered = Wysłano „{ $subject }”, ale ci odbiorcy odrzucili wiadomość: { $recipients }
jmap-submission-kept = Nie wysłano „{ $subject }”: zaplanowane wysyłanie anulowano na serwerze pocztowym. Wiadomość jest w folderze Wersje robocze.
jmap-submission-unavailable = Serwer pocztowy nie podaje już stanu „{ $subject }”. Wiadomość nie zostanie wysłana ponownie: sprawdź Wysłane.
jmap-submission-edit-held = Wysyłanie tej wiadomości zaplanowano na serwerze pocztowym. Anuluj zaplanowane wysyłanie, aby ją edytować, lub wybierz Zmień czas.
jmap-submission-may-have-sent = „{ $subject }” mogła już zostać wysłana. Sprawdź Wysłane, a następnie anuluj zaplanowane wysyłanie.
