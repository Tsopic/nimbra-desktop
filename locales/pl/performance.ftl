settings-performance = Wydajność
settings-performance-detail = Czasy i liczniki od otwarcia Nimbry. Przechowywane tylko w pamięci, nigdy niezapisywane ani niewysyłane.
settings-performance-startup = Uruchamianie
settings-performance-account-switch = Przełączanie konta
settings-performance-folder-switch = Przełączanie folderu
settings-performance-thread-load = Wczytywanie wątku
settings-performance-push-refresh = Od powiadomienia push do odświeżenia
settings-performance-times = { $n ->
    [one] { $count } raz
    [few] { $count } razy
    [many] { $count } razy
   *[other] { $count } raza
}
settings-performance-slowest = { $count }, najdłużej: { $max }
settings-performance-percentiles = p50 { $p50 } · p95 { $p95 }
settings-performance-none = Jeszcze brak
settings-performance-under-ms = <1 ms
settings-performance-ms = { $ms } ms
settings-performance-seconds = { $s } s
settings-performance-cache = Współczynnik trafień w pamięci podręcznej
settings-performance-cache-detail = Na tym urządzeniu znaleziono dane dla { $hits } z { $lookups } zapytań
settings-performance-percent = { $percent }%
settings-performance-jmap = Żądania JMAP
settings-performance-jmap-detail = HTTP { $http } · WebSocket { $websocket } · Pobrania obiektów: { $blobs }
